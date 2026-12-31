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

The [sidebar](../../src/ui/shell.rs) allocates a 32-point square for the [96 px mascot](../../assets/sidebar-cat.png). For optical alignment with the MusicKioku wordmark, the painted mascot moves up by three logical points (three pixels at 100% scaling; two points more than Release #20). Its artwork, size, six-point horizontal gap, layout rectangle and home hit target are unchanged. This shared header works for both service selections, fades as the sidebar collapses, and keeps the service buttons’ own logos. See the refreshed README gallery for the current appearance. The [PR #22 native header capture](https://github.com/Akai-Sin/MusicKioku/blob/c596e1af1bcca207285e287b44e31038f5a80eca/docs/screenshots/sidebar-brand.png) is retained as historical evidence of the earlier one-point adjustment.

[App icon settings](../../src/appicon.rs) keep the saved ID in the profile’s `app_icon` file. The `classic` ID selects Pixel Midnight Memory. The nine alternatives can change the window, tray and supported shortcuts. They leave the sidebar, [embedded Windows icon](../../assets/icon/icon.ico) and [README image](../../assets/icon/icon.png) unchanged. When [Discord](../../src/discord.rs) uses the app icon as its badge, it follows the selected variant.

## Search selection

Only the top search field tints its selection using the current cover accent and background crossfade. Neutral artwork uses charcoal in dark mode. Missing artwork restores gray. The field, border, cursor and other inputs retain their styles.

## README screenshots

The [English](../../README.md#showcase) and [Vietnamese](../readme/README_vi.md#ảnh-chụp-màn-hình) READMEs use seven original 1200 × 780 PNGs captured by the owner. Center [Kioku-chan](../images/kioku-chan.png) at 280 px above the first screenshot, the J-Pop playlist, in both languages. The gallery pairs Home with the queue, sound settings with Song Info, and the JANE DOE screenshot (captioned **Lyrics**) with the Extension Store. Keep the same order in both languages.

The [site in this repository](../../site/index.html) reuses these same seven files. It shows the playlist first, then lyrics and Home alongside their descriptions. Its four tabs show the queue, Bit-Perfect, Song Info and extensions. Jam and Spotify transfer have text only. Preserve the 1200 × 780 frame ratio in [the gallery styles](../../site/styles.css).

[Song Info](../screenshots/song-info-stream.png) shows Uru’s 「君の幸せを」 through Lossless FLAC at 24-bit/48 kHz. Both buffers show 100% (207/207 for the current track and 191/191 for the next). These values describe one session. The [previous local FLAC test](../STATUS.md#2026-12-24--sidebar-mascot-alignment-refinement-and-native-readme-captures) used a different source.

The separate [sidebar close-up](https://github.com/Akai-Sin/MusicKioku/blob/c596e1af1bcca207285e287b44e31038f5a80eca/docs/screenshots/sidebar-brand.png), retained as historical PR #22 evidence rather than a README screenshot, is an unscaled crop of the actual Linux framebuffer of the earlier one-point adjustment, not the current three-point layout. See [manual Windows checks](../operations/TESTING.md#manual-windows-checks) for the separate owner-confirmed Windows review.

Compare against [expected behavior](../product/BEHAVIOR.md). Record manual observations separately from [automated tests](../operations/TESTING.md).
