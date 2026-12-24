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

The [sidebar](../../src/ui/shell.rs) allocates a 32-point square for the [96 px mascot](../../assets/sidebar-cat.png). For optical alignment with the MusicKioku wordmark, the painted mascot moves up by one logical point (one pixel at 100% scaling). Its artwork, size, six-point horizontal gap, layout rectangle and home hit target are unchanged. This shared header works for both service selections, fades as the sidebar collapses, and keeps the service buttons’ own logos. See the [PR #22 native header capture](../screenshots/sidebar-brand.png) and the refreshed README gallery.

[App icon settings](../../src/appicon.rs) keep the saved ID in the profile’s `app_icon` file. The `classic` ID selects Pixel Midnight Memory. The nine alternatives can change the window, tray and supported shortcuts. They leave the sidebar, [embedded Windows icon](../../assets/icon/icon.ico) and [README image](../../assets/icon/icon.png) unchanged. When [Discord](../../src/discord.rs) uses the app icon as its badge, it follows the selected variant.

## README screenshots

The [English](../../README.md#screenshots) and [Vietnamese](../readme/README_vi.md#hình-ảnh-demo) READMEs share six freshly captured PNGs from the native desktop application at [`1d5c25ab25167dde31315ded90fed7b2498a7bac`](https://github.com/Akai-Sin/MusicKioku/commit/1d5c25ab25167dde31315ded90fed7b2498a7bac). The lead image shows JANE DOE. The five feature views show YouTube Music Home, queue mixes, playback settings, song information and source selection, and installed extensions. The full-window PNGs were captured directly with the existing `YTM_SCRIPT` framebuffer hook on Debian 13 Linux (Xvfb, Mesa software rendering, 125% scale), at 1570 × 1110 pixels each. No screenshot pixels were edited, composited or reused.

The default dark theme, cached J-pop Home shelves and paused restored queue use disposable signed-out sample profiles. Album metadata and image-only cover art came from Apple Music; the images were cached ahead of capture and served by a local fixture proxy that rejects other requests. The Japanese display sample is not the song’s lyrics. Installed extension files match the pinned revision `c349ad06f6fbdfb402e5714dcc324d4505924387`. No audio playback, audio download or live account access was used. The Song Info dialog shows offline source selection, not live stream telemetry.

The separate [sidebar close-up](../screenshots/sidebar-brand.png), retained as historical PR #22 evidence rather than a README screenshot, is an unscaled crop of the actual corrected Linux framebuffer from the preview. See [manual Windows checks](../operations/TESTING.md#manual-windows-checks) for the separate owner-confirmed Windows review.

Compare against [expected behavior](../product/BEHAVIOR.md). Record manual observations separately from [automated tests](../operations/TESTING.md).
