<div align="center">
  <img src="assets/icon/icon.png" alt="MusicKioku · Pixel Midnight Memory cat wearing headphones" width="108">
  <h1>MusicKioku</h1>
  <p><strong>Status</strong> · Officially released, in active development</p>
  <hr>
  <p><strong>Play YouTube Music and Spotify on Windows, Linux and macOS.</strong></p>
  <p>Built in Rust with Bit-Perfect playback, AutoMix and extension-based FLAC streaming.</p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku"><img src="https://img.shields.io/badge/Release-MusicKioku-2563eb?style=flat-square" alt="Latest Release"></a>
    <img src="https://img.shields.io/badge/Spotify-Native%20Integration-1db954?style=flat-square&logo=spotify&logoColor=white" alt="Spotify Native Integration">
    <img src="https://img.shields.io/badge/Audio-Bit--Perfect%20%C2%B7%20AutoMix%20%C2%B7%20FLAC-7c3aed?style=flat-square" alt="Bit-Perfect Audio, AutoMix, FLAC">
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-0078d4?style=flat-square" alt="Windows, Linux, macOS">
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-f59e0b?style=flat-square" alt="License: GPL-3.0"></a>
    <img src="https://img.shields.io/badge/Rust-2024%20Edition-dea584?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust">
  </p>

  <p>
    <strong>English</strong> ·
    <a href="docs/readme/README_vi.md">Tiếng Việt</a>
  </p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku"><img src="https://img.shields.io/badge/GET_STARTED-Download-2563eb?style=for-the-badge" alt="Get Started"></a>
    <a href="#features"><img src="https://img.shields.io/badge/FEATURES-Explore-16a34a?style=for-the-badge" alt="Features"></a>
    <a href="#showcase"><img src="https://img.shields.io/badge/SHOWCASE-Gallery-7c3aed?style=for-the-badge" alt="Showcase"></a>
    <a href="#building-from-source"><img src="https://img.shields.io/badge/BUILD-From_Source-ea580c?style=for-the-badge" alt="Build from Source"></a>
  </p>
</div>

<p align="center">
  <img src="docs/images/kioku-chan.png" alt="Kioku-chan wearing lavender headphones among cherry blossom petals" width="280">
</p>

<p align="center">
  <img src="docs/screenshots/j-pop-playlist.png" alt="J-Pop Playlist" width="100%">
</p>

---

## 📑 Table of Contents

- [🌟 About](#about)
- [📸 Showcase](#showcase)
- [✨ Features](#features)
- [📥 Downloads](#downloads)
- [💻 System Requirements](#system-requirements)
- [🚀 Getting Started](#getting-started)
- [📦 Installation](#installation)
- [🧩 Extensions](#extensions)
- [❓ FAQ](#faq)
- [🔒 Privacy &amp; Security](#privacy--security)
- [🔧 Building from Source](#building-from-source)
- [📚 Documentation](#documentation)
- [🤝 Contributing &amp; Translating](#contributing--translating)
- [📜 License &amp; Acknowledgements](#license--acknowledgements)

---

## 🌟 About

Keep your YouTube Music and Spotify libraries separate while using the same player, queue controls and audio settings. Switch services from the sidebar, choose a mix, then open **Song Info** to see what reaches your output device.

---

## 📸 Showcase

<table>
  <tr>
    <td align="center" width="50%">
      <a href="docs/screenshots/youtube-music-home.png"><img src="docs/screenshots/youtube-music-home.png" alt="YouTube Music Home" width="100%"></a><br>
      <strong>📺 YouTube Music Home</strong>
    </td>
    <td align="center" width="50%">
      <a href="docs/screenshots/queue-mix-modes.png"><img src="docs/screenshots/queue-mix-modes.png" alt="Up Next &amp; Mix Modes" width="100%"></a><br>
      <strong>🔀 Up Next &amp; Mix Modes</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <a href="docs/screenshots/sound-bit-perfect.png"><img src="docs/screenshots/sound-bit-perfect.png" alt="Bit-Perfect Audio Settings" width="100%"></a><br>
      <strong>🎧 Bit-Perfect Audio Settings</strong>
    </td>
    <td align="center" width="50%">
      <a href="docs/screenshots/song-info-stream.png"><img src="docs/screenshots/song-info-stream.png" alt="Song Info · Lossless FLAC" width="100%"></a><br>
      <strong>💿 Song Info · Lossless FLAC</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <a href="docs/screenshots/jane-doe.png"><img src="docs/screenshots/jane-doe.png" alt="JANE DOE with synchronized Japanese lyrics and romanization" width="100%"></a><br>
      <strong>🎶 Lyrics</strong>
    </td>
    <td align="center" width="50%">
      <a href="docs/screenshots/extension-store-pair.png"><img src="docs/screenshots/extension-store-pair.png" alt="Extension Store" width="100%"></a><br>
      <strong>🧩 Extension Store</strong>
    </td>
  </tr>
</table>

---

## ✨ Features

| Feature | What you can do |
| --- | --- |
| 🎵 **YouTube Music & Spotify** | Search, play radio and manage playlists in the active service. Access your uploads on YouTube Music and liked songs on Spotify. |
| 🎧 **Bit-Perfect** | Bypass audio effects and software volume. Sample-rate matching depends on the device and OS. Check the actual output in Song Info. |
| 💿 **Lossless FLAC & Hi-Res** | Stream or download FLAC when a source offers it. Check the codec, bit depth and sample rate, or switch sources during playback. |
| 🔀 **[AutoMix](docs/architecture/AUDIO_ENGINE.md#automix) & queue** | Blend tracks with AutoMix or set a 1–12 second crossfade. Build Up Next by artist, album, mood or genre. |
| ⚡ **Full Buffer & preloading** | Preload the next track while the current one plays. Cache up to 256 MiB per track in RAM, keep downloading while paused and seek within cached audio. |
| 🎤 **Lyrics** | Follow synchronized lyrics word by word, with romanization and translations when available. |
| 🎨 **Personalization** | Choose from 30 themes and 10 app icons, or customize your theme with `theme.conf`. |
| 🖥️ **Desktop controls** | Use global shortcuts, media keys and the mini player. Connect Discord, Last.fm or ListenBrainz. |
| 👥 **Listen Together** | Listen in sync with up to 16 people per room. |

<details>
<summary>🌐 21 interface languages and regional variants</summary>

English · Español · Deutsch · 日本語 · Français · Português (Brasil) · Português (Portugal) · Русский · Italiano · Nederlands · Polski · Українська · Türkçe · العربية · हिन्दी · Bahasa Indonesia · Tiếng Việt · ไทย · 한국어 · 简体中文 · 繁體中文

</details>

<details>
<summary>⚡ How buffering works</summary>

Playback starts with one second of decoded audio, or less for shorter tracks. MusicKioku targets a ten-second reserve before prioritizing background work. Larger seekable tracks use a moving window.

- **Full Buffer** keeps up to 256 MiB per track across formats. Downloads continue while paused. Up to 6 workers handle independent ranges or segments. A sequential HTTP 200 transfer uses one response. Seeking within retained data avoids another download.

See the [audio engine](docs/architecture/AUDIO_ENGINE.md#transfer-policy).

</details>

---

## 📥 Downloads

Choose your processor and package. Use **Install** for a regular installation or **Portable** to keep your profile beside the executable.

| Platform | Processor | Install | Portable |
| --- | --- | --- | --- |
| Windows | x64 | [Exe](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Setup.exe) | [Zip](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable.zip) |
| Linux | x64 | [Deb](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku_amd64.deb) | [Tar.gz](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable-linux-x86_64.tar.gz) |
| Linux | ARM64 | [Deb](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku_arm64.deb) | [Tar.gz](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable-linux-aarch64.tar.gz) |
| macOS | Apple Silicon & Intel | [Universal Dmg](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-macOS.dmg) | — |

[Source code](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Source.zip) · [SHA-256 checksums](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/SHA256SUMS.txt)

[Latest release by Akai-Sin](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) · [Installation and updates](#installation)

---

## 💻 System Requirements

- **Windows x64** · WebView2 Runtime for embedded sign-in.
- **Linux x64 or ARM64** · Packages target Ubuntu 24.04. Portable builds also require system libraries including GTK 3, WebKitGTK 4.1 and ALSA. See the included `README.txt`.
- **macOS** · One Universal DMG for Apple Silicon and Intel. The build targets macOS 12.0.

Package checks include launch tests on Linux and macOS runners. Sign-in, playback and device switching on physical hardware still need [manual verification](docs/development/PROGRESS.md).

---

## 🚀 Getting Started

1. [Install MusicKioku](#installation). New profiles start at **100% volume**. Lower your device volume before playing.
2. Select **YouTube Music** or **Spotify** in the sidebar and sign in to access your library.
3. Open **Settings → Extensions** to review the enabled sources. Search for a track, play it and open **Song Info** to check the active source and buffer.

---

## Installation

📦 Verify the package against `SHA256SUMS.txt` from the same release before opening it. If the values differ, stop. See instructions for [Windows](docs/SECURITY.md#checking-windows-downloads) or [Linux and macOS](docs/SECURITY.md#checking-linux-and-macos-downloads).

- 🪟 **Windows x64** · Run `MusicKioku-Setup.exe` for a per-user install, or extract `MusicKioku-Portable.zip` and run `MusicKioku.exe`.
- 🐧 **Linux** · Run `sudo apt install ./MusicKioku_amd64.deb` on x64 or `sudo apt install ./MusicKioku_arm64.deb` on ARM64.
- 📦 **Linux portable** · Extract `MusicKioku-Portable-linux-x86_64.tar.gz` (x64) or `MusicKioku-Portable-linux-aarch64.tar.gz` (ARM64). Follow `README.txt` and run `./musickioku`.
- 🍎 **macOS** · Open `MusicKioku-macOS.dmg` on Apple Silicon or Intel and drag MusicKioku.app to Applications. The app is ad-hoc signed and has no Apple notarization. Gatekeeper may block launch.

**Manual updates.** Close MusicKioku and [back up your profile](docs/operations/ENVIRONMENT.md#profile-location-and-backup) before replacing files. Windows installs under `%LOCALAPPDATA%\MusicKioku` and keeps profiles in `%APPDATA%\MusicKioku\data`. Preserve the local `data` folder for portable builds.

`MusicKioku-Source.zip` contains the source at build time. Later documentation edits appear on `main`.

---

## 🧩 Extensions

New bundled profiles start with **Lossless FLAC** first and **Aura Eclipse · Nuvola** second, both enabled. The built-in store lists these two third-party extensions.

- [Lossless FLAC](https://github.com/vtungo7/ytm-rs-extensions/tree/c349ad06f6fbdfb402e5714dcc324d4505924387/extensions/audio.lossless.flac) by **Lossless Audio** looks for lossless streams and downloads, including Hi-Res when available.
- [Aura Eclipse · Nuvola](https://github.com/vtungo7/ytm-rs-extensions/tree/c349ad06f6fbdfb402e5714dcc324d4505924387/extensions/aura.eclipse.tigro) by **kekkox88** coordinates multiple sources, including FLAC and lower-bandwidth playback options.

Reorder sources under **Settings → Extensions → Priority & extensions**. Smart Priority may try another source first. You can also install trusted extensions manually or from custom Git repositories.

---

## ❓ FAQ

**Why does a track play in AAC or Opus?** A source may have no FLAC match. Playback can fall back according to your settings. A FLAC download never substitutes a lossy file.

**Why does Song Info show “Shared rate + DSP bypass”?** Effects are bypassed, but the output rate has not matched the track. Check your device’s supported sample rates.

**Why is the next track still loading?** With preloading enabled, the player fills the current track’s reserve first. Changing the queue or source can discard an obsolete preload.

---

## 🔒 Privacy & Security

MusicKioku includes no analytics or telemetry. Sign-in sessions use the operating system’s credential store when available. On Unix-like systems, the fallback can be an unencrypted file readable only by its owner. Keep profiles, logs and extension settings private.

[Privacy policy](docs/legal/PRIVACY.md) · [Security and reporting](docs/SECURITY.md)

---

## 🔧 Building from Source

Use stable Rust and the checked-in lockfiles. Follow the [environment guide](docs/operations/ENVIRONMENT.md) and select your build instructions.

- [Windows x64](docs/operations/BUILD.md#windows-x64-build) · GNU Rust toolchain and MSYS2 UCRT64.
- [Linux and macOS](docs/operations/BUILD.md#linux-and-macos) · Ubuntu development libraries or Xcode command line tools.

Optional Last.fm integration reads `YTM_LASTFM_API_KEY` and `YTM_LASTFM_API_SECRET` at compile time. Keep both private.

---

## 📚 Documentation

[Playback and controls](docs/product/BEHAVIOR.md) · [Audio engine](docs/architecture/AUDIO_ENGINE.md) · [Source selection](docs/architecture/EXTENSIONS.md#source-selection) · [Known issues](docs/development/KNOWN_ISSUES.md) · [Changelog](docs/development/CHANGELOG.md)

---

## 🤝 Contributing & Translating

For code changes, start with the [contribution guide](docs/CONTRIBUTING.md) and [tests](docs/operations/TESTING.md). To improve an interface language, follow the [translation guide](docs/development/TRANSLATING.md).

---

## 📜 License & Acknowledgements

MusicKioku is licensed under [GPL-3.0-only](LICENSE). See [NOTICE.md](docs/legal/NOTICE.md) for upstream projects and credits.

MusicKioku is an unofficial third-party client and is not affiliated with YouTube, Google, or Spotify.
