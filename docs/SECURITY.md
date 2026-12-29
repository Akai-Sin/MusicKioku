# Security Policy

## Scope & Credential Hygiene

- **Never commit runtime files or credentials**: The `data/` directory, `storage.json`, `webview*`, `ytmapi.json`, `lyrics_jwt`, `app.ron`, and `*.log` files stay strictly on the user's machine and are excluded via `.gitignore`.
- **Credential storage**: YouTube Music session cookies and Spotify `sp_dc` credentials are stored in the operating system's credential vault (Windows Credential Manager / macOS Keychain / Linux Secret Service) when available. On Unix-like systems the fallback is an unencrypted file accessible to its owner (mode 0600).
- **Third-party extensions**: Community audio/lossless extensions are installed dynamically via the Extension Repo Store or release packages. Never hardcode personal account tokens, API secrets, or private cookies inside `src/` or extension manifests.
- **Build & release artifacts**: Compiled installers (`*.exe`) and portable bundles (`*.zip`) are distributed via GitHub Releases rather than tracked in Git history. Verify `SHA-256` checksums on downloaded binaries before running.

## Checking Linux and macOS downloads

Use the same release author and manifest checks as for Windows. Run `sha256sum MusicKioku_amd64.deb` on Linux or `shasum -a 256 MusicKioku-macos-arm64.dmg` on macOS, substituting your filename. Compare the entire digest against its exact entry before installing. Stop on mismatch. Ad-hoc signing does not establish a verified Apple developer identity. These builds lack notarization. Keep Gatekeeper enabled.

## Checking Windows downloads

Open the [official MusicKioku release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in `Akai-Sin/MusicKioku`. Check the **Latest** label and the release author `Akai-Sin`. GitHub Actions may upload the files on the author’s behalf.

Download the package and `SHA256SUMS.txt` together. In the download folder, compare the PowerShell result with the matching filename in the manifest. For a ZIP, substitute its filename in the first command. Stop if the filename is missing or the digest differs.

```powershell
Get-FileHash -Algorithm SHA256 .\MusicKioku-Setup.exe
Get-Content .\SHA256SUMS.txt
```

The stable download URLs are reused. Use [progress](development/PROGRESS.md) for the current baseline and the [archive](STATUS.md) for build-specific verification. Each digest applies only to its recorded build. Matching a digest confirms file integrity. If antivirus blocks a download, leave protection enabled and report the detection name, file hash if available and build reference. Redact signed download URLs and personal paths.

## Supported Releases

| Release | Status |
| --- | --- |
| [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) (latest release) | Actively maintained |

## Reporting a Vulnerability

Please **do not** disclose security vulnerabilities in public GitHub issues, pull requests, or discussions.

1. Use GitHub **Security › Advisories › Report a vulnerability** (Private Vulnerability Reporting) on this repository if enabled, or contact the maintainer privately before public disclosure.
2. Include steps to reproduce, affected components (`src/audio.rs`, `src/spotify.rs`, `src/ext/`, etc.), and potential impact.
3. Report MusicKioku-specific vulnerabilities through the [MusicKioku security page](https://github.com/Akai-Sin/MusicKioku/security). For vulnerabilities originating in upstream projects, consult [NOTICE.md](legal/NOTICE.md) for the correct upstream repositories and follow their security reporting policies.
