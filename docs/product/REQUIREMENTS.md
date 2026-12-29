# Desktop requirements

MusicKioku brings YouTube Music and Spotify into a native desktop player. The [feature guide](../../README.md#features) describes the controls. Use these acceptance criteria when assessing a change.

| Area | Acceptance criterion | Where to check |
| --- | --- | --- |
| Desktop identity | Keep the optically centered Pixel Midnight Memory cat (painted three logical points above its layout position) and MusicKioku name above both service selectors in the expanded sidebar, without changing the shared header's artwork, dimensions or interaction. Preserve the selected app icon on upgrade. | [UI](../architecture/UI_UX.md) |
| Library and queue | Selecting music from either service preserves track identity and queue order through a transition. Respect the selected mix mode. | [UI](../architecture/UI_UX.md) |
| Playback | Preserve Bit-Perfect, AutoMix, crossfade and output settings. Seeking or replacing a track must not resume the previous stream. | [Audio](../architecture/AUDIO_ENGINE.md) |
| Transfer | Apply Full Buffer across formats. Keep filling during pause within budget, reuse retained data on seek and protect the active track before preloading. | [Transfer policy](../architecture/AUDIO_ENGINE.md#transfer-policy) |
| Search | Keep selected text legible as artwork changes without restyling the field or other inputs. | [Selection](../architecture/UI_UX.md#search-selection) |
| Bundled sources | Offer only Lossless FLAC and Aura Eclipse · Nuvola by default, enabled in that order. Preserve user priorities and custom installation. | [Bundled pair](../architecture/EXTENSIONS.md#bundled-pair) |
| Lossless | Keep strict FLAC downloads lossless even when playback permits a lossy fallback. | [Extensions](../architecture/EXTENSIONS.md) |
| Installation | Preserve existing profiles and user settings through Windows upgrades. Keep Windows and Linux portable data local. Offer Linux x64 and ARM64 DEB and tar.gz packages and a single macOS Universal DMG for Intel and Apple Silicon. | [Behavior](BEHAVIOR.md) |
| Distribution | Keep the stable `MusicKioku` tag, 9 version-free downloads (seven application packages, source and checksums) and `Akai-Sin` as the release author. | [Release checks](../operations/RELEASE.md) |
| Privacy | Keep credentials, personal data and extension state out of source archives and reports. | [Security](../architecture/SECURITY.md) |

Run the relevant [checks](../operations/TESTING.md) on the affected platforms. The [roadmap](ROADMAP.md) separates delivered behavior from future work.
