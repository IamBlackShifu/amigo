//! Bounded parsing, deterministic denial, and redacted in-memory audit evidence.
use sentinel_policy::{evaluate, Denial, POLICY_REVISION};
use serde::{Deserialize, Serialize};

pub const MAX_REQUEST_BYTES: usize = 16_384;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyArgs {}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionRequest {
    pub request_id: String,
    pub capability: String,
    pub args: EmptyArgs,
    pub purpose: String,
    pub schema_version: serde_json::Number,
}

pub fn validate(raw: &[u8]) -> Result<ActionRequest, &'static str> {
    if raw.len() > MAX_REQUEST_BYTES {
        return Err("request_too_large");
    }
    let request: ActionRequest = serde_json::from_slice(raw).map_err(|_| "malformed_request")?;
    let id = request.request_id.as_bytes();
    let valid_id = id.len() == 36
        && id.iter().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                *c == b'-'
            } else {
                c.is_ascii_digit() || (b'a'..=b'f').contains(c)
            }
        });
    if !valid_id
        || request.schema_version.as_f64() != Some(1.0)
        || !(1..=64).contains(&request.capability.chars().count())
        || !(1..=256).contains(&request.purpose.chars().count())
    {
        return Err("malformed_request");
    }
    Ok(request)
}

#[derive(Debug, Serialize)]
pub struct AuditEvent {
    pub sequence: u64,
    pub request_id: Option<String>,
    pub outcome: &'static str,
    pub reason_code: &'static str,
    pub policy_version: u32,
}

#[derive(Default)]
pub struct Broker {
    sequence: u64,
}

impl Broker {
    /// Caller must persist the returned event before enabling future effects.
    /// G0 performs no effects and intentionally stores no raw request payload.
    pub fn propose(&mut self, raw: &[u8]) -> AuditEvent {
        self.sequence += 1;
        let (request_id, reason_code) = match validate(raw) {
            Ok(request) => {
                let code = match evaluate(&request.capability) {
                    Denial::ToolsDisabled => "tools_disabled",
                    Denial::UnknownCapability => "unknown_capability",
                };
                (Some(request.request_id), code)
            }
            Err(code) => (None, code),
        };
        AuditEvent {
            sequence: self.sequence,
            request_id,
            outcome: "denied",
            reason_code,
            policy_version: POLICY_REVISION,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn shared_contract_cases_and_policy_outcomes() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../../../fixtures/action-cases.json")).unwrap();
        let mut broker = Broker::default();
        for case in cases {
            let raw = serde_json::to_vec(&case["request"]).unwrap();
            assert_eq!(
                validate(&raw).is_ok(),
                case["valid"].as_bool().unwrap(),
                "{}",
                case["name"]
            );
            let event = broker.propose(&raw);
            assert_eq!(event.outcome, "denied");
            assert_eq!(event.reason_code, case["code"].as_str().unwrap());
            let audit = serde_json::to_string(&event).unwrap();
            assert!(!audit.contains("Synthetic test"));
            assert!(!audit.contains("command"));
        }
    }

    #[test]
    fn oversized_malformed_and_replayed_requests_stay_denied() {
        let mut broker = Broker::default();
        assert_eq!(
            broker
                .propose(&vec![b' '; MAX_REQUEST_BYTES + 1])
                .reason_code,
            "request_too_large"
        );
        assert_eq!(broker.propose(b"{").reason_code, "malformed_request");
        for _ in 0..2 {
            assert_eq!(broker.propose(br#"{"approved":true}"#).outcome, "denied");
        }
        assert_eq!(broker.sequence, 4);
    }
}
