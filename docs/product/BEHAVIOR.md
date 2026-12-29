# Expected desktop behavior

| Situation | Expected result |
| --- | --- |
| First launch with a new profile | Volume starts at 100%. |
| Upgrade with a saved volume | The saved value wins, including a muted or low level. |
| Windows setup | The default install directory is `%LOCALAPPDATA%\MusicKioku`. The installed profile uses `%APPDATA%\MusicKioku\data`. Setup attempts to correct lowercase default folder names in place. |
| Linux installation | Use the DEB for the matching CPU or extract the matching portable tar.gz and install runtime libraries as described in README.txt. |
| macOS installation | Copy MusicKioku.app from the same Universal DMG on Intel or Apple Silicon. See [Gatekeeper limitations](../development/KNOWN_ISSUES.md). |
| Switch services | The expanded header stays the same: the mascot is painted three logical points above its original layout position to align optically with the wordmark. Clicking the unchanged cat or MusicKioku hit target opens the selected service’s home. |
| Change the app icon | The window and tray use the selected icon. The sidebar and embedded Windows executable icons retain Pixel Midnight Memory. |
| Portable launch | The application keeps its local `data` folder. |
| Queue preload enabled | Fetch audio for one upcoming track. A changed queue invalidates obsolete work. |
| Pause during playback | Full Buffer continues filling eligible tracks across formats while paused. A healthy source can reach 100% within the [transfer limit](../architecture/AUDIO_ENGINE.md#transfer-policy). |
| Seek or exceed the budget | Reuse retained data. Oversized seekable tracks use a sliding window. Over-budget sequential responses fail. |
| Select text in the top search field | The [selection](../architecture/UI_UX.md#search-selection) follows the current cover. Missing artwork restores gray. Other inputs retain their styles. |
| New bundled profile or built-in Store refresh | Start with Lossless FLAC #1 and Aura Eclipse · Nuvola #2. Refresh keeps the built-in catalog limited to this pair without resetting saved priorities or restricting custom sources. |
| Extension verification, settings, playback or background activity | Send every extension notice to its log. Keep interactive sign-in and native application messages available. |
| Distribution | Publish under [Akai-Sin](../operations/RELEASE.md#release-author) with MusicKioku branding and [version-free asset names](../operations/RELEASE.md). Keep release presentation free of a “What’s new” section. Preserve technical identifiers needed for compatibility. |

The owner must authorize a change to the official release separately. For evidence of these behaviors, see [regression checks](../operations/TESTING.md) and [decisions](../architecture/DECISIONS.md).
