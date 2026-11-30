# ADR 0005: Windows and Linux portability

Status: accepted.

Use Tauri 2 with React/TypeScript, independently testable Rust crates and Python 3.13. Keep the Tauri crate outside the core Cargo workspace so broker tests do not require a GUI toolchain. Platform capabilities are empty at G0, notification returns `unsupported`, and system summary reports only the compile target OS. No unsafe fallback is permitted.

CI must run core checks on Windows and Linux; GUI builds require MSVC/WebView2 or WebKitGTK system prerequisites. A web build is not evidence of a running desktop application. Packaging and visual/accessibility validation remain explicitly reported gates.
