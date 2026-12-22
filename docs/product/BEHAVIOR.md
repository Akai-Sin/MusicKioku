# Expected desktop behavior

| Situation | Expected result |
| --- | --- |
| First launch with a new profile | Volume starts at 100%. |
| Upgrade with a saved volume | The saved value wins, including a muted or low level. |
| Windows setup | The default install directory is `%LOCALAPPDATA%\MusicKioku`. The installed profile uses `%APPDATA%\MusicKioku\data`. Setup attempts to correct lowercase default folder names in place. |
| Portable launch | The application keeps its local `data` folder. |
| Queue preload enabled | Fetch audio for one upcoming track. A changed queue invalidates obsolete work. |
| Pause during direct Hi-Res FLAC playback | Eligible streams continue filling under the [bounded policy](../architecture/AUDIO_ENGINE.md). |
| Extension verification, settings, playback or background activity | Send every extension notice to its log. Keep interactive sign-in and native application messages available. |
| Distribution | Use MusicKioku branding and [version-free asset names](../operations/RELEASE.md). Keep release presentation free of a “What’s new” section. Preserve technical identifiers needed for compatibility. |

The owner must authorize a change to the official release separately. For evidence of these behaviors, see [regression checks](../operations/TESTING.md) and [decisions](../architecture/DECISIONS.md).
