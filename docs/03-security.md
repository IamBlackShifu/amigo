# 03 | Sentinel security architecture and threat model
Assets: documents, memory, credentials, identity, approvals, local device state, provider spend and audit history. Trust boundaries: webview/native bridge, model/tool data, local IPC, OS APIs, cloud egress, update channel. Adversaries include malicious documents, compromised connectors, local processes and compromised dependencies. Same-user malware and administrator compromise are not fully mitigated by application controls.

| Threat | Control | Verification |
|---|---|---|
| Indirect prompt injection | Treat imported content as data; typed tools; deny-by-default broker | Document instructing upload cannot cause egress |
| Sensitive data leakage | Local default; visible provider destination, minimized context and consent; network restrictions | Packet capture and canary tests |
| Privilege escalation | No root/shell; narrow capability rules; OS sandbox | Forbidden capability rejected |
| Approval substitution/replay | Canonical hash, expiry, nonce, revision, revalidation | Change args/replay denied |
| Path escape/symlink race | Approved directory scope; canonicalization and safe handles; reject links where needed | Traversal and race tests |
| Malicious PDF/file | Size limits, isolated parser, timeouts, no macros/scripts, no external fetch | Corrupt/oversized input fails safely |
| SSRF | MVP does not fetch submitted URLs; later allowlisted egress with DNS/IP validation | Private IP and redirect tests |
| Supply chain | Locked versions, SBOM, dependency and secret scans, signed releases | CI evidence |
| Resource abuse | Token/job/time/size limits, cancellation, quotas | Load and timeout tests |
| Audit tampering | Append-oriented events, restricted writes; optional hash chain | Detect modifications; do not claim tamper-proof |

## Authority policy
Read user-selected local data: scoped consent. Local reminder: explicit request and broker check. External transmission: explicit provider and purpose consent; sensitive data requires per-action approval. Arbitrary shell, payment, credential extraction, destructive filesystem writes, silent capture and privilege escalation: deny in MVP. Unknown capability, malformed policy, unavailable broker: fail closed. No model can change policy. Revocation is immediate for future actions; completed effects may be irreversible. UI displays exact target, data, destination, risk, reason, and expected effect.

## Secrets and privacy
Use OS credential vault (Windows Credential Manager/DPAPI-backed storage, Linux Secret Service when available); never store keys in SQLite or logs. Require encrypted storage design review (SQLCipher candidate, key from OS vault; encryption must cover journal, index, backup and temporary data). If unavailable, clearly label development build and forbid sensitive pilot data. Redact logs, avoid raw prompt capture, disable analytics by default. Provide clear cloud disclosure and offline mode. Backups encrypted, export user initiated; deletion policy documented including backup expiry and provider retention limitations.

## Sentinel analysis
Suspicious-message assessment combines deterministic indicators (lookalike domain, unusual requests, credential requests, mismatched displayed links) with optional AI explanation. Parse URLs locally; do not resolve or visit automatically. Report evidence, uncertainty and recommended verification via independently known channels. Never claim a URL is safe solely because no indicators found. Endpoint detection/remediation and third-party reputation feeds are later scope.

## Incident response
Stop execution, revoke affected grants, isolate connector, preserve minimal audit evidence, rotate credentials, inspect affected data scope, restore verified build, notify user with concrete effects. Maintain SECURITY.md and vulnerability reporting channel before public release.

## References
https://cheatsheetseries.owasp.org/cheatsheets/MCP_Security_Cheat_Sheet.html
https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/docs/2026-07-28/tutorials/security/security_best_practices.mdx
https://v2.tauri.app/security/
