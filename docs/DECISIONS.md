# Decisions
1. Use the `tinyasr` Rust crate, pinned to 0.1.0. The upstream manifest identifies the crate as Apache-2.0.
2. Input is 16 kHz mono f32; both `.gz` assets are unpacked in memory after hash checks.
3. The current UI is a Win32 brooch and console status window. A settings window and tray are not implemented.
4. License audit: the Rust dependency graph is emitted as `app/licenses.html` in the Windows artifact using
   cargo-about. The application declares GPL-3.0-or-later, TinyASR 0.1.0 declares Apache-2.0, and Silero VAD
   declares MIT. The bundled TinyASR model files do not record their exact upstream revision; verify their
   provenance before distributing the installer.
