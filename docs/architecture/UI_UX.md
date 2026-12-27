# Desktop UI and interaction

Use [src/ui](../../src/ui/) for screens, [theme.rs](../../src/theme.rs) for shared appearance and [i18n.rs](../../src/i18n.rs) for localization. Route visible strings through `tr!(...)` and maintain [English keys](../../locales/en-US/). Follow the [translation guide](../development/TRANSLATING.md).

| Interaction | Check |
| --- | --- |
| Switch between YouTube Music and Spotify | The expanded sidebar keeps the optically centered Pixel Midnight Memory cat and MusicKioku name on one line, including at minimum width. Clicking the header opens the current service’s home. The service buttons keep their original artwork. |
| Check the default app icon | The executable, installer, shortcuts, window, tray and both READMEs use Pixel Midnight Memory. Preserve explicit choices of other icons in Settings. |
| Start playback and change tracks | Title, artist, selected queue entry and playback position refer to the same track. Preserve the current layout. |
| Change volume and restart | A saved level survives restart. Test a fresh profile separately. |
| Verify an extension during playback | The extension log records the notice without a popup. |
| Request sign-in or trigger a native message | The relevant application UI remains visible. |

## Icon assets and settings

The [sidebar](../../src/ui/shell.rs) allocates a 32-point square for the [96 px mascot](../../assets/sidebar-cat.png). For optical alignment with the MusicKioku wordmark, the painted mascot moves up by three logical points (three pixels at 100% scaling; two points more than Release #20). Its artwork, size, six-point horizontal gap, layout rectangle and home hit target are unchanged. This shared header works for both service selections, fades as the sidebar collapses, and keeps the service buttons’ own logos. See the refreshed README gallery for the current appearance. The [PR #22 native header capture](../screenshots/sidebar-brand.png) is retained as historical evidence of the earlier one-point adjustment.

[App icon settings](../../src/appicon.rs) keep the saved ID in the profile’s `app_icon` file. The `classic` ID selects Pixel Midnight Memory. The nine alternatives can change the window, tray and supported shortcuts. They leave the sidebar, [embedded Windows icon](../../assets/icon/icon.ico) and [README image](../../assets/icon/icon.png) unchanged. When [Discord](../../src/discord.rs) uses the app icon as its badge, it follows the selected variant.

## Search selection

Only the top search field tints its selection using the current cover accent and background crossfade. Neutral artwork uses charcoal in dark mode. Missing artwork restores gray. The field, border, cursor and other inputs retain their styles.

## README screenshots

The [English](../../README.md#screenshots) and [Vietnamese](../readme/README_vi.md#hình-ảnh-demo) READMEs share six native Linux screenshots. [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27) refreshed the lead image, YouTube Music Home, queue, playback settings and extensions using paused sessions with cached J-pop artwork and sample text. Song Info retains the [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) capture of fragrance by Mahiru.

The Song Info capture shows actual telemetry for a user-authorized local FLAC served by a compatible local HTTPS fixture through the unchanged bundled Lossless FLAC extension. The application reports FLAC 24-bit/48 kHz stereo, 1855 kbps, Pinned Balanced (~576 KiB), and a completed 100% buffer (183/183, 45.6 MB). Its host and resolution latency are local test results, not live Tidal or another provider's performance. No live account or external provider access was used. Only the screenshot image, including the displayed album artwork, is committed; the audio file, private source path and runtime profile are not part of the repository.

The separate [sidebar close-up](../screenshots/sidebar-brand.png), retained as historical PR #22 evidence rather than a README screenshot, is an unscaled crop of the actual Linux framebuffer of the earlier one-point adjustment, not the current three-point layout. See [manual Windows checks](../operations/TESTING.md#manual-windows-checks) for the separate owner-confirmed Windows review.

Compare against [expected behavior](../product/BEHAVIOR.md). Record manual observations separately from [automated tests](../operations/TESTING.md).
