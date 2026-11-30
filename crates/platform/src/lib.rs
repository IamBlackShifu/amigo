//! No operating-system effects are enabled at G0.
pub fn capabilities() -> &'static [&'static str] {
    &[]
}

pub fn system_summary() -> &'static str {
    std::env::consts::OS
}

pub fn notify(_title: &str) -> Result<(), &'static str> {
    Err("unsupported")
}

#[cfg(test)]
mod tests {
    #[test]
    fn unsupported_is_explicit() {
        assert!(super::capabilities().is_empty());
        assert_eq!(super::notify("Synthetic reminder"), Err("unsupported"));
    }
}
