use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct IncomingMessage {
    pub to_user_name: String,
    pub from_user_name: String,
    pub create_time: i64,
    pub msg_type: String,

    #[serde(default)]
    pub content: Option<String>,
    #[serde(default, rename = "MsgId")]
    pub msg_id: Option<i64>,
    #[serde(default)]
    pub media_id: Option<String>,
    #[serde(default, rename = "PicUrl")]
    pub pic_url: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub recognition: Option<String>,
    #[serde(default)]
    pub thumb_media_id: Option<String>,
    #[serde(default, rename = "Location_X")]
    pub location_x: Option<f64>,
    #[serde(default, rename = "Location_Y")]
    pub location_y: Option<f64>,
    #[serde(default)]
    pub scale: Option<i32>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "Url")]
    pub url: Option<String>,

    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub event_key: Option<String>,
}

pub fn parse(xml: &str) -> Result<IncomingMessage, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

/// Encrypted envelope sent by WeChat in safe / compat mode.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct EncryptedEnvelope {
    #[serde(default)]
    pub to_user_name: Option<String>,
    pub encrypt: String,
}

pub fn parse_encrypted(xml: &str) -> Result<EncryptedEnvelope, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

/// Build the outer encrypted reply XML wrapping an already-encrypted payload.
pub fn build_encrypted_envelope(
    encrypt_b64: &str,
    msg_signature: &str,
    timestamp: &str,
    nonce: &str,
) -> String {
    format!(
        "<xml>\
<Encrypt><![CDATA[{enc}]]></Encrypt>\
<MsgSignature><![CDATA[{sig}]]></MsgSignature>\
<TimeStamp>{ts}</TimeStamp>\
<Nonce><![CDATA[{nonce}]]></Nonce>\
</xml>",
        enc = encrypt_b64,
        sig = msg_signature,
        ts = timestamp,
        nonce = nonce,
    )
}

pub fn build_text_reply(to_user: &str, from_user: &str, content: &str) -> String {
    let create_time = chrono::Utc::now().timestamp();
    let safe_content = content.replace("]]>", "]]&gt;");
    format!(
        "<xml>\
<ToUserName><![CDATA[{to}]]></ToUserName>\
<FromUserName><![CDATA[{from}]]></FromUserName>\
<CreateTime>{ct}</CreateTime>\
<MsgType><![CDATA[text]]></MsgType>\
<Content><![CDATA[{content}]]></Content>\
</xml>",
        to = to_user,
        from = from_user,
        ct = create_time,
        content = safe_content,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_message() {
        let xml = r#"<xml>
            <ToUserName><![CDATA[gh_abc]]></ToUserName>
            <FromUserName><![CDATA[openid_xyz]]></FromUserName>
            <CreateTime>1700000000</CreateTime>
            <MsgType><![CDATA[text]]></MsgType>
            <Content><![CDATA[hello]]></Content>
            <MsgId>1234567890123456</MsgId>
        </xml>"#;
        let m = parse(xml).unwrap();
        assert_eq!(m.msg_type, "text");
        assert_eq!(m.content.as_deref(), Some("hello"));
        assert_eq!(m.msg_id, Some(1234567890123456));
    }

    #[test]
    fn parses_subscribe_event() {
        let xml = r#"<xml>
            <ToUserName><![CDATA[gh_abc]]></ToUserName>
            <FromUserName><![CDATA[openid_xyz]]></FromUserName>
            <CreateTime>1700000000</CreateTime>
            <MsgType><![CDATA[event]]></MsgType>
            <Event><![CDATA[subscribe]]></Event>
        </xml>"#;
        let m = parse(xml).unwrap();
        assert_eq!(m.msg_type, "event");
        assert_eq!(m.event.as_deref(), Some("subscribe"));
    }
}
