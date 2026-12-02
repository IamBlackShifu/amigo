# ADR 0006: G1 chat transport, egress and credentials

Status: implemented; native cloud confirmation hardening is verified in the G1 report.

The native main webview can invoke six typed chat/vault commands through an explicit Tauri application permission. No remote origins or general shell, file or HTTP permissions are granted. The dialog plugin is registered for Rust-owned native prompts only; its JavaScript permissions are not granted to the webview.

The demo provider runs in a desktop-owned Python subprocess using inherited stdin/stdout pipes, isolated Python startup, a fixed interpreter/script path, one bounded request and bounded response frames. No listener, caller-selected executable or caller-selected path exists. Rust owns cancellation and worker lifetime. This is development packaging: the repository virtual environment is required until G4 provides bundled sidecars.

Rust sends model requests only to fixed Ollama loopback and OpenAI HTTPS endpoints. Redirects and ambient proxies are disabled. Provider errors terminate the request without fallback. A cloud request is blocked by default. Enabling cloud does not send anything; each message needs a 60-second single-use ticket and a Rust-triggered native system confirmation. Rust verifies the ticket, creates the confirmation text from the immutable pending request, and opens the OS dialog before beginning the request. Directly invoking the Tauri run command cannot skip this confirmation. Control characters in the prompt are escaped in the native display. Cancel, dialog failure, expiry or offline revocation prevents sending. Offline changes revoke pending tickets and cancel an active request. Already transmitted content cannot be recalled.

The native dialog uses `tauri-plugin-dialog` 2.7.1, the newest reviewed release compatible with the repository's Rust 1.92 toolchain. Linux selects the XDG portal backend to avoid a second incompatible GTK dependency. Its plugin commands are not granted to the webview. The first/default action is Deny. The typed dialog result must be the custom Send action to authorize transmission; generic OK/Yes, Cancel and dismissal do not authorize it.

Credentials use keyring's Windows Credential Manager / Linux Secret Service implementation. They are not returned to the webview after saving. Missing or locked vaults fail closed; there is no file fallback. The typed vault command necessarily receives the key entered by the user; it is cleared from the input immediately after submission. No memory-erasure guarantee is claimed.

Only the current message is transmitted. History holds at most 20 exchanges in UI memory and is cleared on application restart or request. Persistence is intentionally deferred until encrypted storage is reviewed. Provider context does not silently include earlier messages.

Requests are bounded to 4,096 UTF-8 bytes, 512 output tokens, 120 seconds, one active request, 16 KiB frames, 64 KiB display output and 1 MiB total response. Cloud requests reserve a conservative input-byte budget plus output/protocol allowance from a 32,768-unit session budget. This limits requests, not monetary spend; exact pricing depends on the selected model.

A local Ollama service is separately administered and trusted. Its own model downloads and remote integrations are outside AMIGO's OS enforcement. Known cloud model names must not be used. No network capability is granted to model output, and the general tool broker remains deny-only.

OS isolation, physical memory erasure, persistent audit, production packaging, Linux vault runtime and live paid-provider verification are not implied by this design.

A bounded in-memory audit buffer retains the last 100 chat outcomes using request ID, provider, outcome, reason code and policy revision only. It contains no prompt, response or credential. Durable audit storage and a user-facing audit viewer remain G3 work.
