use sha1::{Digest, Sha1};

pub fn check_signature(token: &str, timestamp: &str, nonce: &str, signature: &str) -> bool {
    let mut arr = [token, timestamp, nonce];
    arr.sort_unstable();
    let joined: String = arr.concat();

    let mut hasher = Sha1::new();
    hasher.update(joined.as_bytes());
    let hex_str = hex::encode(hasher.finalize());

    hex_str.eq_ignore_ascii_case(signature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_matches_wechat_spec() {
        let token = "wxrs-token";
        let timestamp = "1700000000";
        let nonce = "abc123";

        let mut arr = [token, timestamp, nonce];
        arr.sort_unstable();
        let joined: String = arr.concat();
        let mut hasher = Sha1::new();
        hasher.update(joined.as_bytes());
        let expected = hex::encode(hasher.finalize());

        assert!(check_signature(token, timestamp, nonce, &expected));
        assert!(!check_signature(token, timestamp, nonce, "0000"));
    }
}
