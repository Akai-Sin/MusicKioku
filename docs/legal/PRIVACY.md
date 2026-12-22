# Privacy

MusicKioku collects no telemetry, analytics, or crash reports of its own and runs without embedded accounts. Network requests go directly from your machine to the services required by features you actively use:

- **YouTube Music & Google** (`music.youtube.com`, `youtube.com`, `youtubei.googleapis.com`, `googlevideo.com`, `googleusercontent.com`, `accounts.google.com`): browsing, search, radio, playback, library, likes, playlists, uploads, and sign-in. See [credential storage](../SECURITY.md) for platform details.
- **Spotify Web Player** (`open.spotify.com`, `api-partner.spotify.com`, `spclient.wg.spotify.com`, `accounts.spotify.com`): native Spotify Home, Library, Liked Songs, Playlist management, Search, Radio/Mix recommendations, and metadata lookup. When signed in, the app stores your `sp_dc` cookie locally for later sign-ins.
- **Lyrics Providers** (Better Lyrics, Unison, LRCLib, and configured multi-source fallback providers): receives track title, artist, album, duration, or video ID to fetch synced karaoke/LRC lyrics and optional translations/romanization.
- **Songlink and Deezer** — When an extension needs a recording identifier (ISRC) and neither the track nor the local cache provides one, MusicKioku may send a YouTube Music URL containing the video ID to `api.song.link`. It can then request track details from `api.deezer.com` using a Deezer track ID. If the ISRC is still missing, MusicKioku can search Deezer by song title and, when available, primary artist.
- **Extensions and the Repo Store** — MusicKioku contacts GitHub, GitLab or Codeberg for extension manifests. Enabled extensions can contact their providers to verify access, stream audio or download FLAC files. Extension settings and secrets are stored locally in `data/extensions/<id>/storage.json`.
- **SponsorBlock, Last.fm, ListenBrainz, Discord Rich Presence, Shazam Recognition, AirPlay/mDNS**: network activity depends on the features you enable.

Extension notices appear only in the extension log. Automatic verification runs in the background when allowed. If it requires interaction, MusicKioku waits until you request sign-in before opening a visible WebView2 window. Review logs for private details before sharing them.

**Local data**

MusicKioku caches catalog lookups in `data/catalog.json`, keyed by video ID or by normalized title and artist. Entries can include the ISRC, Deezer track ID, title, artist, album and duration. The cache also records unsuccessful lookups.

Personal data, WebView profiles, extension `storage.json`, and playback logs live solely inside your local `data/` folder (or `%APPDATA%\MusicKioku\data` for installed builds) and are never included in this repository or release packages.
