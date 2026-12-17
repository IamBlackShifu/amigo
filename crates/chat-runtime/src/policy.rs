use crate::chat_v2::LocalChatRequestV2;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tokio::sync::watch;
use uuid::Uuid;

pub const SESSION_BUDGET: usize = 32_768;
pub const OUTPUT_TOKENS: usize = 512;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Demo,
    Ollama,
    Openai,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    pub provider: Provider,
    pub model: String,
    pub prompt: String,
}

impl ChatRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.prompt.trim().is_empty() || self.prompt.len() > 4096 {
            return Err("invalid_prompt");
        }
        if self.provider != Provider::Demo
            && (self.model.is_empty()
                || self.model.len() > 128
                || !self
                    .model
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_./:".contains(&c)))
        {
            return Err("invalid_model");
        }
        if self.provider == Provider::Ollama && self.model.to_ascii_lowercase().contains("cloud") {
            return Err("remote_ollama_model_denied");
        }
        if self.model.len() > 128 {
            return Err("invalid_model");
        }
        Ok(())
    }

    pub fn destination(&self) -> &'static str {
        match self.provider {
            Provider::Demo => "Desktop-owned Python demo worker",
            Provider::Ollama => "http://127.0.0.1:11434/api/chat",
            Provider::Openai => "https://api.openai.com/v1/chat/completions",
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Proposal {
    pub id: String,
    pub request: ChatRequest,
    pub destination: &'static str,
    pub expires_in_seconds: u64,
    pub output_token_limit: usize,
}

#[derive(Clone, Serialize)]
pub struct LocalProposalV2 {
    pub id: String,
    pub request: LocalChatRequestV2,
    pub destination: &'static str,
    pub expires_in_seconds: u64,
    pub output_token_limit: usize,
}

struct PendingV2 {
    proposal: LocalProposalV2,
    created: Instant,
}

pub struct Pending {
    pub proposal: Proposal,
    pub created: Instant,
}

#[derive(Clone, Serialize)]
pub struct AuditRecord {
    pub request_id: Option<String>,
    pub provider: Provider,
    pub outcome: &'static str,
    pub reason_code: Option<&'static str>,
    pub policy_version: u32,
}

pub struct Session {
    pub audit: std::collections::VecDeque<AuditRecord>,
    pub offline: bool,
    pub pending: Option<Pending>,
    pending_v2: Option<PendingV2>,
    pub active: Option<(String, watch::Sender<bool>)>,
    pub remaining_budget: usize,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            audit: std::collections::VecDeque::new(),
            offline: true,
            pending: None,
            pending_v2: None,
            active: None,
            remaining_budget: SESSION_BUDGET,
        }
    }
}

impl Session {
    pub fn record(
        &mut self,
        request_id: Option<String>,
        provider: Provider,
        outcome: &'static str,
        reason_code: Option<&'static str>,
    ) {
        if self.audit.len() == 100 {
            self.audit.pop_front();
        }
        self.audit.push_back(AuditRecord {
            request_id,
            provider,
            outcome,
            reason_code,
            policy_version: 1,
        });
    }
    pub fn prepare(&mut self, request: ChatRequest) -> Result<Proposal, &'static str> {
        request.validate()?;
        if self.active.is_some() {
            return Err("busy");
        }
        if self.offline && request.provider == Provider::Openai {
            return Err("offline");
        }
        let proposal = Proposal {
            id: Uuid::new_v4().to_string(),
            destination: request.destination(),
            request,
            expires_in_seconds: 60,
            output_token_limit: OUTPUT_TOKENS,
        };
        self.pending_v2 = None;
        self.pending = Some(Pending {
            proposal: proposal.clone(),
            created: Instant::now(),
        });
        Ok(proposal)
    }

    /// Local-only structured proposal; shares the V1 active slot.
    pub fn prepare_v2(
        &mut self,
        request: LocalChatRequestV2,
    ) -> Result<LocalProposalV2, &'static str> {
        request.validate()?;
        if self.active.is_some() {
            return Err("busy");
        }
        let proposal = LocalProposalV2 {
            id: Uuid::new_v4().to_string(),
            request,
            destination: "http://127.0.0.1:11434/api/chat",
            expires_in_seconds: 60,
            output_token_limit: OUTPUT_TOKENS,
        };
        self.pending = None;
        self.pending_v2 = Some(PendingV2 {
            proposal: proposal.clone(),
            created: Instant::now(),
        });
        Ok(proposal)
    }

    pub fn begin_v2(
        &mut self,
        id: &str,
    ) -> Result<(LocalChatRequestV2, watch::Receiver<bool>), &'static str> {
        if self.active.is_some() {
            return Err("busy");
        }
        let pending = self.pending_v2.as_ref().ok_or("approval_missing")?;
        if pending.proposal.id != id {
            return Err("approval_mismatch");
        }
        let pending = self.pending_v2.take().ok_or("approval_missing")?;
        if pending.created.elapsed() >= Duration::from_secs(60) {
            return Err("approval_expired");
        }
        let request = pending.proposal.request;
        request.validate()?;
        let (tx, rx) = watch::channel(false);
        self.active = Some((id.to_owned(), tx));
        Ok((request, rx))
    }

    pub fn confirmation_message(&self, id: &str) -> Result<Option<String>, &'static str> {
        let pending = self.pending.as_ref().ok_or("approval_missing")?;
        if pending.proposal.id != id {
            return Err("approval_mismatch");
        }
        if pending.created.elapsed() >= Duration::from_secs(60) {
            return Err("approval_expired");
        }
        let request = &pending.proposal.request;
        request.validate()?;
        if request.provider != Provider::Openai {
            return Ok(None);
        }
        if self.offline {
            return Err("offline");
        }
        let escaped_prompt = request.prompt.escape_debug().to_string();
        Ok(Some(format!(
            "Send this exact message to OpenAI at api.openai.com?\n\
             Model: {}\n\
             Output limit: {OUTPUT_TOKENS} tokens\n\
             Provider charges and retention rules may apply.\n\
             The message expires for approval after 60 seconds.\n\n\
             Exact message (control characters escaped):\n\"{escaped_prompt}\"",
            request.model
        )))
    }

    pub fn begin(
        &mut self,
        id: &str,
    ) -> Result<(ChatRequest, watch::Receiver<bool>), &'static str> {
        if self.active.is_some() {
            return Err("busy");
        }
        let pending = self.pending.as_ref().ok_or("approval_missing")?;
        if pending.proposal.id != id {
            return Err("approval_mismatch");
        }
        // Consume even an expired proposal: tickets are always single use.
        let pending = self.pending.take().ok_or("approval_missing")?;
        if pending.created.elapsed() >= Duration::from_secs(60) {
            return Err("approval_expired");
        }
        let request = pending.proposal.request;
        request.validate()?;
        if self.offline && request.provider == Provider::Openai {
            return Err("offline");
        }
        if request.provider == Provider::Openai {
            // Conservative byte-based input reservation plus output and protocol allowance.
            let reservation = request.prompt.len() + OUTPUT_TOKENS + 256;
            if reservation > self.remaining_budget {
                return Err("session_budget_exhausted");
            }
            self.remaining_budget -= reservation; // No refund on unknown provider outcomes.
        }
        let (tx, rx) = watch::channel(false);
        self.active = Some((id.to_owned(), tx));
        Ok((request, rx))
    }

    pub fn cancel(&self, id: &str) -> Result<(), &'static str> {
        let (active_id, sender) = self.active.as_ref().ok_or("not_running")?;
        if id != active_id {
            return Err("request_mismatch");
        }
        sender.send(true).map_err(|_| "not_running")
    }

    pub fn set_offline(&mut self, offline: bool) {
        self.offline = offline;
        self.pending = None;
        self.pending_v2 = None;
        if let Some((_, cancel)) = &self.active {
            let _ = cancel.send(true);
        }
    }

    pub fn deny(&mut self, id: &str) {
        if self
            .pending_v2
            .as_ref()
            .is_some_and(|pending| pending.proposal.id == id)
        {
            self.pending_v2 = None;
            self.record(
                Some(id.to_owned()),
                Provider::Ollama,
                "denied",
                Some("user_denied"),
            );
            return;
        }
        if let Some(pending) = self
            .pending
            .as_ref()
            .filter(|pending| pending.proposal.id == id)
        {
            let provider = pending.proposal.request.provider;
            self.pending = None;
            self.record(Some(id.to_owned()), provider, "denied", Some("user_denied"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(provider: Provider) -> ChatRequest {
        ChatRequest {
            provider,
            model: "synthetic".into(),
            prompt: "Synthetic prompt".into(),
        }
    }

    #[test]
    fn offline_fails_closed_and_provider_is_immutable() {
        let mut s = Session::default();
        assert!(matches!(
            s.prepare(request(Provider::Openai)),
            Err("offline")
        ));
        let p = s.prepare(request(Provider::Ollama)).unwrap();
        assert!(matches!(s.begin("forged"), Err("approval_mismatch")));
        let (r, _) = s.begin(&p.id).unwrap();
        assert_eq!(r.provider, Provider::Ollama);
        s.active = None;
        assert!(matches!(s.begin(&p.id), Err("approval_missing")));
    }

    #[test]
    fn revocation_expiry_and_budget() {
        let mut s = Session {
            offline: false,
            ..Session::default()
        };
        let p = s.prepare(request(Provider::Openai)).unwrap();
        s.set_offline(true);
        assert!(s.begin(&p.id).is_err());
        s.set_offline(false);
        let p = s.prepare(request(Provider::Openai)).unwrap();
        s.pending.as_mut().unwrap().created -= Duration::from_secs(61);
        assert!(matches!(s.begin(&p.id), Err("approval_expired")));
        let p = s.prepare(request(Provider::Openai)).unwrap();
        s.remaining_budget = 0;
        assert!(matches!(s.begin(&p.id), Err("session_budget_exhausted")));
    }

    #[test]
    fn cloud_confirmation_is_bound_to_pending_request_and_escapes_controls() {
        let mut s = Session {
            offline: false,
            ..Session::default()
        };
        let mut cloud = request(Provider::Openai);
        cloud.prompt = "Synthetic\n\0message".into();
        let proposal = s.prepare(cloud).unwrap();
        let message = s.confirmation_message(&proposal.id).unwrap().unwrap();
        assert!(message.contains("api.openai.com"));
        assert!(message.contains("Synthetic\\n\\0message"));
        assert!(!message.contains('\0'));
        assert_eq!(s.confirmation_message("forged"), Err("approval_mismatch"));

        s.deny(&proposal.id);
        assert!(s.confirmation_message(&proposal.id).is_err());
        assert_eq!(s.audit.back().unwrap().reason_code, Some("user_denied"));
    }

    #[test]
    fn local_providers_do_not_require_cloud_confirmation() {
        let mut s = Session::default();
        let proposal = s.prepare(request(Provider::Demo)).unwrap();
        assert_eq!(s.confirmation_message(&proposal.id).unwrap(), None);
    }

    #[test]
    fn cancel_identity_and_invalid_inputs() {
        let mut s = Session::default();
        let p = s.prepare(request(Provider::Demo)).unwrap();
        let (_, rx) = s.begin(&p.id).unwrap();
        assert!(s.cancel("other").is_err());
        assert!(!*rx.borrow());
        s.cancel(&p.id).unwrap();
        assert!(*rx.borrow());
        let mut invalid = request(Provider::Demo);
        invalid.prompt = "x".repeat(4097);
        assert!(invalid.validate().is_err());
        assert!(serde_json::from_str::<ChatRequest>(
            r#"{"provider":"shell","model":"","prompt":"x"}"#
        )
        .is_err());
        assert!(serde_json::from_str::<ChatRequest>(
            r#"{"provider":"demo","model":"","prompt":"x","approved":true}"#
        )
        .is_err());
    }
}

#[cfg(test)]
mod v2_lifecycle_tests {
    use super::*;
    use serde_json::json;

    fn local() -> LocalChatRequestV2 {
        serde_json::from_value(json!({
            "schema_version":2, "provider":"ollama", "model":"synthetic",
            "messages":[{"role":"user","content":"First"},{"role":"assistant","content":"Reply"},{"role":"user","content":"Next"}]
        })).unwrap()
    }

    fn single() -> ChatRequest {
        ChatRequest {
            provider: Provider::Ollama,
            model: "synthetic".into(),
            prompt: "Hello".into(),
        }
    }

    #[test]
    fn immutable_single_use_and_shared_cancellation_slot() {
        let mut session = Session::default();
        let mut proposal = session.prepare_v2(local()).unwrap();
        proposal.request.messages[0].content = "Changed".into();
        assert!(matches!(
            session.begin_v2("wrong"),
            Err("approval_mismatch")
        ));
        assert!(matches!(
            session.begin(&proposal.id),
            Err("approval_missing")
        ));
        let (request, cancel) = session.begin_v2(&proposal.id).unwrap();
        assert_eq!(request.messages[0].content, "First");
        assert!(matches!(session.prepare(single()), Err("busy")));
        assert!(matches!(session.prepare_v2(local()), Err("busy")));
        assert!(session.cancel("wrong").is_err());
        session.cancel(&proposal.id).unwrap();
        assert!(*cancel.borrow());
        session.active = None;
        assert!(matches!(
            session.begin_v2(&proposal.id),
            Err("approval_missing")
        ));
    }

    #[test]
    fn expiry_revocation_and_cross_version_replacement() {
        let mut session = Session::default();
        let first = session.prepare_v2(local()).unwrap();
        session.pending_v2.as_mut().unwrap().created -= Duration::from_secs(61);
        assert!(matches!(
            session.begin_v2(&first.id),
            Err("approval_expired")
        ));
        assert!(matches!(
            session.begin_v2(&first.id),
            Err("approval_missing")
        ));
        let second = session.prepare_v2(local()).unwrap();
        session.set_offline(false);
        assert!(matches!(
            session.begin_v2(&second.id),
            Err("approval_missing")
        ));
        let third = session.prepare_v2(local()).unwrap();
        session.deny(&third.id);
        assert!(matches!(
            session.begin_v2(&third.id),
            Err("approval_missing")
        ));
        let fourth = session.prepare_v2(local()).unwrap();
        let legacy = session.prepare(single()).unwrap();
        assert!(matches!(
            session.begin_v2(&fourth.id),
            Err("approval_missing")
        ));
        session.prepare_v2(local()).unwrap();
        assert!(matches!(session.begin(&legacy.id), Err("approval_missing")));
    }

    #[test]
    fn invalid_provider_cannot_obtain_ticket() {
        let mut session = Session::default();
        let mut request = local();
        request.provider = "openai".into();
        assert!(session.prepare_v2(request).is_err());
        assert!(session.pending_v2.is_none());
    }
}
