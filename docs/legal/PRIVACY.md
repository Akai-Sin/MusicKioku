# Privacy

MusicKioku collects no telemetry, analytics, or crash reports of its own and runs without embedded accounts. Network requests go directly from your machine to the services required by features you actively use:

- **YouTube Music & Google** (`music.youtube.com`, `youtube.com`, `youtubei.googleapis.com`, `googlevideo.com`, `googleusercontent.com`, `accounts.google.com`): browsing, search, radio, playback, library, likes, playlists, uploads, and sign-in. See [credential storage](../SECURITY.md) for platform details.
- **Spotify Web Player** (`open.spotify.com`, `api-partner.spotify.com`, `spclient.wg.spotify.com`, `accounts.spotify.com`): native Spotify Home, Library, Liked Songs, Playlist management, Search, Radio/Mix recommendations, and metadata lookup. When signed in, the app stores your `sp_dc` cookie locally for later sign-ins.
- **Lyrics Providers** (Better Lyrics, Unison, LRCLib, and configured multi-source fallback providers): receives track title, artist, album, duration, or video ID to fetch synced karaoke/LRC lyrics and optional translations/romanization.
- **User-Installed Extensions & Repo Store** (GitHub, GitLab, Codeberg, and third-party lossless bridge endpoints you enable): extension manifests, verification popups (via WebView2), and FLAC stream/download resolution occur only for extensions you explicitly install/enable. Extension settings and secrets stay in local `data/extensions/<id>/storage.json` on your computer.
- **SponsorBlock, Last.fm, ListenBrainz, Discord Rich Presence, Shazam Recognition, AirPlay/mDNS**: network activity depends on the features you enable.

All extension notices go to the extension log without appearing as on-screen notifications. WebView2 can still open for interactive sign-in. Review logs for private details before sharing them.

**Local data**

Personal data, WebView profiles, extension `storage.json`, and playback logs live solely inside your local `data/` folder (or `%APPDATA%\MusicKioku\data` for installed builds) and are never included in this repository or release packages.
