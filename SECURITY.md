# Security status

AMIGO G0 is a development scaffold for synthetic data only. No production sandbox, encrypted store, credential vault or endpoint protection is implemented.

All broker actions are denied. Do not add execution capabilities without typed contracts, deterministic policy tests, authenticated identity, audit handling and a reviewed trust boundary. Model output and imported text cannot grant authority.

There is no public vulnerability reporting channel yet. Do not publish real secrets or personal data in issues. Establish a private reporting channel and incident-response ownership before public release.

The design threat model is in docs/03-security.md; current enforcement and limitations are in docs/09-development.md.
