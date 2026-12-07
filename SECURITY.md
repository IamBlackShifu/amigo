# Security status

AMIGO G1 is a development build for synthetic data only. An OS credential vault is implemented; no production sandbox, encrypted content store or endpoint protection is claimed.

All general tool-broker actions are denied. G1 model requests use fixed Rust-controlled destinations and explicit per-message cloud confirmation. Do not add execution capabilities without typed contracts, deterministic policy tests, authenticated identity, audit handling and a reviewed trust boundary. Model output and imported text cannot grant authority.

There is no public vulnerability reporting channel yet. Do not publish real secrets or personal data in issues. Establish a private reporting channel and incident-response ownership before public release.

The design threat model is in docs/03-security.md; current enforcement and limitations are in docs/09-development.md.
