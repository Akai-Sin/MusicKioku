# Desktop UI and interaction

Use [src/ui](../../src/ui/) for screens, [theme.rs](../../src/theme.rs) for shared appearance and [i18n.rs](../../src/i18n.rs) for localization. Route visible strings through `tr!(...)` and maintain [English keys](../../locales/en-US/). Follow the [translation guide](../development/TRANSLATING.md).

| Interaction | Check |
| --- | --- |
| Switch between YouTube Music and Spotify | The expanded sidebar keeps the sleeping cat and MusicKioku name on one line, including at minimum width. Clicking the header opens the current service’s home. The service buttons below and the application icon retain their own artwork. |
| Start playback and change tracks | Title, artist, selected queue entry and playback position refer to the same track. Preserve the current layout. |
| Change volume and restart | A saved level survives restart. Test a fresh profile separately. |
| Verify an extension during playback | The extension log records the notice without a popup. |
| Request sign-in or trigger a native message | The relevant application UI remains visible. |

Compare against [expected behavior](../product/BEHAVIOR.md). Record manual observations separately from [automated tests](../operations/TESTING.md).
