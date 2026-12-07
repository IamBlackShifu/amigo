//! Secrets are never returned to the webview or persisted in application files.
use keyring::Entry;

fn entry() -> Result<Entry, &'static str> {
    Entry::new("com.iloc.amigo.dev", "openai-api-key").map_err(|_| "vault_unavailable")
}

pub fn save(secret: String) -> Result<(), &'static str> {
    if secret.len() < 16 || secret.len() > 4096 || secret.chars().any(char::is_whitespace) {
        return Err("invalid_key");
    }
    entry()?
        .set_password(&secret)
        .map_err(|_| "vault_unavailable")
}

pub fn remove() -> Result<(), &'static str> {
    entry()?
        .delete_credential()
        .map_err(|_| "vault_delete_failed")
}

pub(crate) fn load() -> Result<String, &'static str> {
    entry()?
        .get_password()
        .map_err(|_| "credential_unavailable")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_credentials_are_rejected_before_vault_access() {
        assert_eq!(save("short".into()), Err("invalid_key"));
        assert_eq!(save("synthetic key with spaces".into()), Err("invalid_key"));
    }

    #[test]
    #[ignore = "requires an available user OS credential vault"]
    fn os_vault_round_trip() {
        struct Cleanup(Entry);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = self.0.delete_credential();
            }
        }
        let name = format!("synthetic-{}", uuid::Uuid::new_v4());
        let entry = Cleanup(Entry::new("com.iloc.amigo.test", &name).unwrap());
        entry
            .0
            .set_password("synthetic-vault-test-not-a-real-key")
            .unwrap();
        assert_eq!(
            entry.0.get_password().unwrap(),
            "synthetic-vault-test-not-a-real-key"
        );
        entry.0.delete_credential().unwrap();
        assert!(entry.0.get_password().is_err());
    }
}
