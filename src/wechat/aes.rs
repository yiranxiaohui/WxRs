use aes::cipher::{
    block_padding::NoPadding, BlockDecryptMut, BlockEncryptMut, KeyIvInit,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use sha1::{Digest, Sha1};
use thiserror::Error;

type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;
type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;

/// WeChat-specific PKCS#7 padding: block size 32 (matches AES-256 key length),
/// not the AES cipher block size of 16. Bytes [N]*N are appended where
/// N = 32 - (msg_len % 32), giving N in [1, 32].
const WX_PAD_BLOCK: usize = 32;

#[derive(Debug, Error)]
pub enum AesError {
    #[error("invalid EncodingAESKey: {0}")]
    InvalidKey(String),
    #[error("base64 decode failed: {0}")]
    Decode(String),
    #[error("AES decrypt failed: {0}")]
    Decrypt(String),
    #[error("appid mismatch: expected {expected}, got {got}")]
    AppIdMismatch { expected: String, got: String },
    #[error("msg_signature mismatch")]
    SignatureMismatch,
    #[error("plaintext malformed: {0}")]
    Malformed(String),
}

#[derive(Clone)]
pub struct AesKey {
    pub key: [u8; 32],
}

impl AesKey {
    fn iv(&self) -> [u8; 16] {
        self.key[..16].try_into().expect("32 >= 16")
    }
}

/// Decode WeChat's EncodingAESKey (43-char base64, missing padding) into a 32-byte AES key.
pub fn decode_aes_key(encoding_aes_key: &str) -> Result<AesKey, AesError> {
    if encoding_aes_key.len() != 43 {
        return Err(AesError::InvalidKey(format!(
            "expected 43 chars, got {}",
            encoding_aes_key.len()
        )));
    }
    let padded = format!("{}=", encoding_aes_key);
    let bytes = B64
        .decode(padded.as_bytes())
        .map_err(|e| AesError::InvalidKey(e.to_string()))?;
    if bytes.len() != 32 {
        return Err(AesError::InvalidKey(format!(
            "decoded len {} != 32",
            bytes.len()
        )));
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&bytes);
    Ok(AesKey { key })
}

/// Decrypt the WeChat-encrypted payload. Returns the plaintext message XML.
///
/// Layout after AES-CBC decrypt + PKCS#7 unpad:
///   [16 random bytes] [4 BE u32 msg_len] [msg bytes] [appid bytes]
pub fn decrypt(
    cipher_b64: &str,
    key: &AesKey,
    expected_appid: &str,
) -> Result<String, AesError> {
    let cipher = B64
        .decode(cipher_b64.trim().as_bytes())
        .map_err(|e| AesError::Decode(e.to_string()))?;

    if cipher.is_empty() || cipher.len() % 16 != 0 {
        return Err(AesError::Decrypt(format!(
            "ciphertext len {} is not a positive multiple of 16",
            cipher.len()
        )));
    }

    let mut buf = cipher;
    let iv = key.iv();
    let plain_full = Aes256CbcDec::new(&key.key.into(), &iv.into())
        .decrypt_padded_mut::<NoPadding>(&mut buf)
        .map_err(|e| AesError::Decrypt(e.to_string()))?;

    // Strip WeChat-style PKCS#7 (block=32). pad ∈ [1, 32].
    let pad = *plain_full
        .last()
        .ok_or_else(|| AesError::Malformed("empty plaintext".into()))?
        as usize;
    if pad == 0 || pad > WX_PAD_BLOCK || pad > plain_full.len() {
        return Err(AesError::Malformed(format!("invalid pad byte: {pad}")));
    }
    let plain = &plain_full[..plain_full.len() - pad];

    if plain.len() < 20 {
        return Err(AesError::Malformed("plaintext < 20 bytes".into()));
    }
    let msg_len =
        u32::from_be_bytes(plain[16..20].try_into().unwrap()) as usize;
    if plain.len() < 20 + msg_len {
        return Err(AesError::Malformed(format!(
            "plaintext len {} < 20+msg_len {}",
            plain.len(),
            msg_len
        )));
    }
    let msg = std::str::from_utf8(&plain[20..20 + msg_len])
        .map_err(|e| AesError::Malformed(e.to_string()))?;
    let appid = std::str::from_utf8(&plain[20 + msg_len..])
        .map_err(|e| AesError::Malformed(e.to_string()))?;

    if appid != expected_appid {
        return Err(AesError::AppIdMismatch {
            expected: expected_appid.into(),
            got: appid.into(),
        });
    }

    Ok(msg.to_owned())
}

/// Encrypt a plaintext message XML for WeChat. Returns base64-encoded ciphertext.
pub fn encrypt(message: &str, key: &AesKey, appid: &str) -> Result<String, AesError> {
    encrypt_with_prefix(message, key, appid, None)
}

fn encrypt_with_prefix(
    message: &str,
    key: &AesKey,
    appid: &str,
    fixed_prefix: Option<[u8; 16]>,
) -> Result<String, AesError> {
    let prefix = fixed_prefix.unwrap_or_else(|| {
        let mut buf = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut buf);
        buf
    });

    let msg_bytes = message.as_bytes();
    let appid_bytes = appid.as_bytes();
    let msg_len = (msg_bytes.len() as u32).to_be_bytes();

    let mut plain =
        Vec::with_capacity(16 + 4 + msg_bytes.len() + appid_bytes.len());
    plain.extend_from_slice(&prefix);
    plain.extend_from_slice(&msg_len);
    plain.extend_from_slice(msg_bytes);
    plain.extend_from_slice(appid_bytes);

    // WeChat-style PKCS#7: pad to block of 32.
    let pad = WX_PAD_BLOCK - (plain.len() % WX_PAD_BLOCK);
    plain.extend(std::iter::repeat(pad as u8).take(pad));

    let iv = key.iv();
    let cipher = Aes256CbcEnc::new(&key.key.into(), &iv.into())
        .encrypt_padded_vec_mut::<NoPadding>(&plain);
    Ok(B64.encode(cipher))
}

/// Compute WeChat msg_signature: sha1(sorted([token, timestamp, nonce, encrypt]).concat()).
pub fn msg_signature(token: &str, timestamp: &str, nonce: &str, encrypt: &str) -> String {
    let mut arr = [token, timestamp, nonce, encrypt];
    arr.sort_unstable();
    let joined: String = arr.concat();
    let mut h = Sha1::new();
    h.update(joined.as_bytes());
    hex::encode(h.finalize())
}

pub fn check_msg_signature(
    token: &str,
    timestamp: &str,
    nonce: &str,
    encrypt: &str,
    expected: &str,
) -> bool {
    msg_signature(token, timestamp, nonce, encrypt).eq_ignore_ascii_case(expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A valid 43-char EncodingAESKey for tests: base64('wxrs-test-key-thirty-two-bytes!!') with `=` trimmed.
    const TEST_AES_KEY: &str = "d3hycy10ZXN0LWtleS10aGlydHktdHdvLWJ5dGVzISE";

    #[test]
    fn decode_key_rejects_wrong_length() {
        assert!(decode_aes_key("short").is_err());
    }

    #[test]
    fn decode_key_accepts_43_chars() {
        let key = decode_aes_key(TEST_AES_KEY).unwrap();
        assert_eq!(key.key.len(), 32);
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let key = decode_aes_key(TEST_AES_KEY).unwrap();
        let appid = "wx_test_app";
        let msg = "<xml><Content>hello, 世界</Content></xml>";
        let cipher = encrypt(msg, &key, appid).unwrap();
        let plain = decrypt(&cipher, &key, appid).unwrap();
        assert_eq!(plain, msg);
    }

    #[test]
    fn decrypt_appid_mismatch() {
        let key = decode_aes_key(TEST_AES_KEY).unwrap();
        let cipher = encrypt("payload", &key, "wx_one").unwrap();
        let err = decrypt(&cipher, &key, "wx_two").unwrap_err();
        assert!(matches!(err, AesError::AppIdMismatch { .. }));
    }

    #[test]
    fn msg_signature_matches_spec() {
        // Order-independent: same set of values yields same signature.
        let s1 = msg_signature("tok", "1", "n", "e");
        let s2 = msg_signature("e", "n", "1", "tok");
        assert_eq!(s1, s2);
        assert!(check_msg_signature("tok", "1", "n", "e", &s1));
    }
}
