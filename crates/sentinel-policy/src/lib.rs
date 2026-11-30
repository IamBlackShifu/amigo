//! G0 has an empty execution allowlist. Model output never grants authority.
pub const POLICY_REVISION: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum Denial {
    ToolsDisabled,
    UnknownCapability,
}

pub fn evaluate(capability: &str) -> Denial {
    match capability {
        "demo.noop" => Denial::ToolsDisabled,
        _ => Denial::UnknownCapability,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_capability_can_execute() {
        assert_eq!(evaluate("demo.noop"), Denial::ToolsDisabled);
        for name in ["shell.exec", "network.fetch", "file.delete", "", "admin"] {
            assert_eq!(evaluate(name), Denial::UnknownCapability);
        }
    }
}
