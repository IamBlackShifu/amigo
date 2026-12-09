//! Isolated local chat contract. Not connected to IPC or transport yet.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalChatRequestV2 {
    pub schema_version: u8,
    pub provider: String,
    pub model: String,
    pub messages: Vec<Message>,
}

impl LocalChatRequestV2 {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.schema_version != 2 || self.provider != "ollama" {
            return Err("invalid_local_chat_contract");
        }
        if self.model.is_empty()
            || self.model.len() > 128
            || !self
                .model
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_./:".contains(&c))
            || self.model.to_ascii_lowercase().contains("cloud")
        {
            return Err("invalid_model");
        }
        if self.messages.is_empty() || self.messages.len() > 11 || self.messages.len() % 2 != 1 {
            return Err("invalid_messages");
        }
        let mut bytes = 0usize;
        for (index, message) in self.messages.iter().enumerate() {
            let expected = if index % 2 == 0 {
                Role::User
            } else {
                Role::Assistant
            };
            // Match ECMAScript trim whitespace, including BOM but not NEL.
            if message.role != expected || message.content.chars().all(js_whitespace) {
                return Err("invalid_messages");
            }
            bytes = bytes.saturating_add(message.content.len());
            if bytes > 4096 {
                return Err("invalid_messages");
            }
        }
        Ok(())
    }
}

fn js_whitespace(c: char) -> bool {
    matches!(c, '\u{0009}'..='\u{000D}' | '\u{0020}' | '\u{00A0}' | '\u{1680}' |
        '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' |
        '\u{3000}' | '\u{FEFF}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn shared_validation_cases() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../../../fixtures/chat-v2-cases.json")).unwrap();
        for case in cases {
            let accepted = serde_json::from_value::<LocalChatRequestV2>(case["request"].clone())
                .is_ok_and(|request| request.validate().is_ok());
            assert_eq!(
                accepted,
                case["valid"].as_bool().unwrap(),
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn aggregate_utf8_boundary() {
        let mut request: LocalChatRequestV2 = serde_json::from_value(json!({
            "schema_version": 2, "provider": "ollama", "model": "synthetic",
            "messages": [{"role": "user", "content": "é".repeat(2048)}]
        }))
        .unwrap();
        assert!(request.validate().is_ok());
        request.messages[0].content.push('a');
        assert!(request.validate().is_err());
    }
}
