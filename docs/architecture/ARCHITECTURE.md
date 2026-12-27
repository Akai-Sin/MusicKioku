# Desktop architecture

Start at [main.rs](../../src/main.rs) for application wiring. The Rust 2024 package uses eframe and egui. Dependencies and local patches are declared in [Cargo.toml](../../Cargo.toml).

| Change | Trace the path | Boundary to preserve |
| --- | --- | --- |
| Desktop branding | [Sidebar header](../../src/ui/shell.rs), [app icon](../../src/appicon.rs) and [Discord badge](../../src/discord.rs) | The service selector controls navigation. The saved icon variant controls supported OS surfaces and the optional app-icon badge. |
| User action | [UI](../../src/ui/) → [backend](../../src/backend.rs) | Keep queue state aligned with the selected track. |
| Source selection | Backend → [extension manager](../../src/ext/mod.rs) → [worker](../../src/ext/runtime.rs) | Distinguish provider results, notices and interactive authentication. |
| Playback | [Stream](../../src/stream.rs) → [audio](../../src/audio.rs) → output device | [Full Buffer](AUDIO_ENGINE.md#transfer-policy) governs retention and scheduling. Decoder priming and device buffering have separate roles. |
| Downloads | [Downloads](../../src/downloads.rs) and extension lossless selection | Preserve the requested format. |
| Local state | [Windows paths](../../src/windows_paths.rs), [vault](../../src/vault.rs), [installer](../../installer_win/) | Preserve profile location and credential handling. |

For a track that starts late, identify whether the delay precedes source selection, the first bytes or audio output. Follow [performance](PERFORMANCE.md) for the measurement boundaries and [decisions](DECISIONS.md) before changing a policy.
