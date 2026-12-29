# The Garden Scribe

Offline Windows dictation in Hindi or English. The app recognizes speech on the PC and types committed words into the window that had focus when dictation started.

![The Garden Scribe brooch artwork at five DPI sizes](docs/images/brooch-300.png)

The previews below are the actual transparent brooch assets bundled with the app, converted from its BGRA files. They are product artwork, not screenshots of a running app.

| 150 × 117 px | 188 × 147 px | 225 × 176 px | 263 × 205 px | 300 × 234 px |
|---:|---:|---:|---:|---:|
| <img src="docs/images/brooch-150.png" width="75" alt="Brooch asset, 150 pixels wide"> | <img src="docs/images/brooch-188.png" width="75" alt="Brooch asset, 188 pixels wide"> | <img src="docs/images/brooch-225.png" width="75" alt="Brooch asset, 225 pixels wide"> | <img src="docs/images/brooch-263.png" width="75" alt="Brooch asset, 263 pixels wide"> | <img src="docs/images/brooch-300.png" width="75" alt="Brooch asset, 300 pixels wide"> |

## Use

- Press **Alt + Space** to start or stop dictation. If another app has claimed it, the app falls back to **Ctrl + Alt + Space**.
- Choose Hindi or English on first launch. Run `garden-scribe.exe --choose` to change the language.
- The brooch appears while listening and shows microphone level. Right-click it to cancel the current take.
- Recognition runs locally. Speech audio and recognized text are not sent to a server.

The current build has a console status window. A painted main window, settings screen, tray controls, microphone picker, and shortcut picker are not implemented yet.

## Download a Windows build

Open **Actions → windows-app** and download the `TheGardenScribe-Windows-x64` artifact from a successful run. The workflow creates a GitHub Release for version tags such as `v0.1.0` only after signing succeeds and the `MODEL_LICENSE_AUDIT_CONFIRMED` repository variable is set to `true`. Otherwise the build artifact remains available from Actions without publishing a release.

To have GitHub sign both files, obtain a Windows code-signing certificate from a certificate authority and add these repository Actions secrets:

- `WINDOWS_SIGNING_PFX_BASE64`: the code-signing PFX encoded as Base64.
- `WINDOWS_SIGNING_PFX_PASSWORD`: the PFX password.

Convert the PFX to Base64 in PowerShell with `[Convert]::ToBase64String([IO.File]::ReadAllBytes('.\publisher.pfx')) | Set-Clipboard`, then paste that value into the first secret. Keep the PFX and password out of the repository. The workflow signs the executable and installer with SHA-256, timestamps them, and verifies both signatures. Without a certificate, the workflow still builds unsigned files and Windows may show an unknown publisher warning. This project cannot create a trusted publisher certificate.

Set `MODEL_LICENSE_AUDIT_CONFIRMED=true` under **Settings → Secrets and variables → Actions → Variables** only after confirming the bundled model terms and recording the source revision in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Build on Windows

Install Rust using [rustup](https://rust-lang.org/tools/install/) and install the Visual Studio C++ Build Tools workload. Install NSIS with:

```powershell
winget install --exact --id NSIS.NSIS
```

Then open PowerShell in this folder and run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\build.ps1
```

The script checks formatting, runs unit tests, compiles the release executable, generates a dependency license report, and creates the installer. The resulting files are:

```text
app\target\release\garden-scribe.exe
TheGardenScribe-Windows-x64-Setup.exe
```

The first build downloads Rust dependencies from crates.io.

## License and model provenance

The application source declares GPL-3.0-or-later. CI generates full license notices for the locked Rust dependency graph and includes them in the installer. Public upstream sources currently show conflicting license labels for TinyASR model files. Verify their exact revision and license before publishing or redistributing a built installer. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Project status

The dictation engine and non-activating brooch are implemented in source. This workspace has not built or run the Windows executable. The Windows workflow is the build path and should be treated as the first end-to-end verification.
