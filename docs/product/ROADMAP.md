# Desktop roadmap

## Delivered

The player supports [Full Buffer across formats](../architecture/AUDIO_ENGINE.md#transfer-policy), sequential HTTP 200 playback, Windows profile upgrades and log-only extension notices. [Release history](../development/CHANGELOG.md) links these changes to their verification records.

- [Release #16](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283) shipped Extension Resolution.
- [Release #17](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482) kept the MusicKioku header visible when switching services.
- [Release #18](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099) introduced Pixel Midnight Memory as the default icon and sidebar artwork.
- [Release #19](../development/PROGRESS.md#release-19) applied the approved PNG across the desktop app, installer, web assets and README previews.
- [Release #24](../development/PROGRESS.md#release-24) introduced Linux x64 and ARM64 packages and separate Mac downloads.
- [Release #25](../development/PROGRESS.md#release-25) combined Intel and Apple Silicon into one Universal DMG. Linux keeps both DEB and portable options. Physical playback checks and Apple notarization remain [open](../development/TASKS.md).
- [Release #26](../development/PROGRESS.md#release-26) shipped the local gallery with the same seven screenshots as both READMEs.

After build #19, [both README galleries](../architecture/UI_UX.md#readme-screenshots) received native captures. The same Windows build was reissued under `Akai-Sin`. The [publisher](../operations/RELEASE.md#release-author) now checks that account on every update.

The [interface guide](../architecture/UI_UX.md) describes how saved icon choices work.

## Maintenance

Keep playback, extensions and saved data compatible. During authorized dependency maintenance, revisit GTK3 compatibility and the vendored GLib fix under the [security procedure](../architecture/SECURITY.md).

## In active development

MusicKioku Desktop is officially released and in active development. See [progress](../development/PROGRESS.md) for release verification and [research](../development/RESEARCH.md) for the scope and limits of the tests.
