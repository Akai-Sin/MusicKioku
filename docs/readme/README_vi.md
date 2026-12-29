<div align="center">
  <img src="../../assets/icon/icon.png" alt="MusicKioku · Mèo Pixel Midnight Memory đeo tai nghe" width="108">
  <h1>MusicKioku</h1>
  <p><strong>Trạng thái</strong> · Đã phát hành bản chính thức, đang phát triển</p>
  <hr>
  <p><strong>Trình phát nhạc native cho YouTube Music &amp; Spotify hỗ trợ Bit-Perfect Audio, AutoMix &amp; Lossless FLAC.</strong></p>
  <p>Viết bằng Rust với <code>egui</code> và <code>rodio</code> — không dùng Electron, khớp sample-rate phần cứng trực tiếp, Queue Mix thông minh và kho Extension cài từ Git.</p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku"><img src="https://img.shields.io/badge/Ph%C3%A1t%20h%C3%A0nh-MusicKioku-2563eb?style=flat-square" alt="Phát hành mới nhất"></a>
    <img src="https://img.shields.io/badge/Spotify-T%C3%ADch%20h%E1%BB%A3p%20Native-1db954?style=flat-square&logo=spotify&logoColor=white" alt="Spotify Native">
    <img src="https://img.shields.io/badge/%C3%82m%20thanh-Bit--Perfect%20%C2%B7%20AutoMix%20%C2%B7%20FLAC-7c3aed?style=flat-square" alt="Bit-Perfect, AutoMix, FLAC">
    <img src="https://img.shields.io/badge/N%E1%BB%81n%20t%E1%BA%A3ng-Windows%20%7C%20Linux%20%7C%20macOS-0078d4?style=flat-square" alt="Windows, Linux, macOS">
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/Gi%E1%BA%A5y%20ph%C3%A9p-GPL--3.0-f59e0b?style=flat-square" alt="GPL-3.0"></a>
    <img src="https://img.shields.io/badge/Rust-2024%20Edition-dea584?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  </p>

  <p>
    <a href="../../README.md">English</a> ·
    <strong>Tiếng Việt</strong>
  </p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku"><img src="https://img.shields.io/badge/T%E1%BA%A2I_V%E1%BB%80-C%C3%A0i_%C4%91%E1%BA%B7t-2563eb?style=for-the-badge" alt="Tải về"></a>
    <a href="#tính-năng-nổi-bật"><img src="https://img.shields.io/badge/T%C3%8DNH_N%C4%82NG-Kh%C3%A1m_ph%C3%A1-16a34a?style=for-the-badge" alt="Tính năng"></a>
    <a href="#ảnh-chụp-màn-hình"><img src="https://img.shields.io/badge/SCREENSHOTS-%E1%BA%A2nh_giao_di%E1%BB%87n-7c3aed?style=for-the-badge" alt="Ảnh chụp màn hình"></a>
    <a href="#tự-biên-dịch-từ-mã-nguồn"><img src="https://img.shields.io/badge/BUILD-M%C3%A3_ngu%E1%BB%93n-ea580c?style=for-the-badge" alt="Build từ mã nguồn"></a>
  </p>
</div>

<p align="center">
  <img src="../screenshots/jane-doe.png" alt="JANE DOE với lời bài hát tiếng Nhật và phiên âm" width="100%">
</p>

---

## 📑 Mục lục

- [🌟 Tổng quan tính năng](#tổng-quan-tính-năng)
- [✨ Tính năng nổi bật](#tính-năng-nổi-bật)
- [📸 Ảnh chụp màn hình](#ảnh-chụp-màn-hình)
- [📥 Cài đặt](#cài-đặt)
- [🪟 Cài đặt và cập nhật trên Windows](#cài-đặt-và-cập-nhật-trên-windows)
- [🔧 Tự biên dịch từ mã nguồn](#tự-biên-dịch-từ-mã-nguồn)
- [🔒 Bảo mật &amp; Quyền riêng tư](#bảo-mật--quyền-riêng-tư)
- [🤝 Đóng góp và dịch thuật](#đóng-góp-và-dịch-thuật)
- [📜 Giấy phép &amp; Ghi nhận](#giấy-phép--ghi-nhận)

---

## 🌟 Tổng quan tính năng

| Tính năng | Mô tả |
| --- | --- |
| 🦀 Giao diện & Audio Engine bằng Rust (`egui` + `rodio`) | Ứng dụng desktop native, không dùng Electron |
| 📺 YouTube Music Feed, Thư viện, Uploads & Radio | Tích hợp trực tiếp |
| 🎵 **Không gian đa nền tảng (`YouTube \| Spotify`)** | **Spotify Home, Thư viện, Tìm kiếm tách riêng, Thả tim & Tạo Playlist thật** |
| 📻 **Đề xuất bài tiếp theo bên Spotify** | Tự động nạp **Spotify Radio / Mix** vào hàng chờ khi chọn bài ở Search/Home |
| 🔀 **Chế độ Mix trong Hàng chờ (Up Next)** | **Similar · AI Mix · Artist · Album · Mood · Genre · Remix** |
| 🎧 **Chế độ Bit-Perfect Audio** | **Bypass toàn bộ DSP + khớp sample-rate phần cứng** kèm hiển thị thông số trực tiếp |
| 🎚️ **Spotify-style AutoMix & Crossfade** | **AutoMix** (ước lượng BPM, cắt lặng `-46 dB`, equal-power sine/cosine & **DJ bass-swap 140 Hz**) + Crossfade 1–12s |
| 💿 **Tải & Phát Lossless FLAC đa nguồn** | Định tuyến nguồn lossless đa luồng, tải file **`.flac` chuẩn container** & đổi luồng khi đang phát |
| 🔎 **Kiểm tra thông số luồng (Song Info)** | Hiển thị **Codec, bit depth, kHz, routing mode, thanh tiến độ buffer & trạng thái Bit-Perfect/AutoMix** |
| 🧩 **Kho Extension từ Git Repo** | Thêm extension trực tiếp từ link **GitHub / GitLab / Codeberg** & sắp xếp độ ưu tiên nguồn |
| ⚡ **Tải trước thích ứng bài kế tiếp** | Tải trước toàn bộ khi điều kiện cho phép, ưu tiên bài đang phát và tìm trước nguồn Extension |

---

## ✨ Tính năng nổi bật

### 🎵 1. Trải nghiệm đa nền tảng: YouTube Music & Spotify tách biệt
- **Tiêu đề thanh bên.** Khi mở rộng thanh bên, mèo pixel được căn giữa theo thị giác với tên MusicKioku phía trên hai nút YouTube và Spotify. Nhấn vào mèo hoặc tên ứng dụng để về trang chủ của dịch vụ đang chọn.
- **Chuyển nhanh giữa 2 nền tảng (`YouTube | Spotify`):** Khi đứng ở tab YouTube Music, tìm kiếm và thao tác thuộc về YouTube Music; khi chuyển sang Spotify, Trang chủ, Thư viện, Tìm kiếm, nút Thả tim (Liked Songs) và Tạo Playlist đều đồng bộ trực tiếp với tài khoản Spotify của bạn (hỗ trợ hiển thị avatar tài khoản).
- **Cơ chế Next bài / Đề xuất chuẩn Spotify:** Chọn một bài hát đơn lẻ ở trang Tìm kiếm hoặc Trang chủ Spotify sẽ phát ngay bài đó và tự động nạp các bài tương tự vào **Tiếp theo (Up Next)** thay vì nhét các kết quả search còn lại vào hàng chờ; chọn phát Album/Playlist vẫn giữ danh sách kèm nối Autoplay khi hết list.

### 🔀 2. Chế độ Mix bài ngay trong Hàng chờ (Up Next)
Tùy biến hàng chờ chỉ bằng một cú bấm cho cả **Spotify** và **YouTube Music**:
- **Tương tự (Similar)** · **AI Mix** · **Theo nghệ sĩ (Artist)** · **Theo album (Album)**
- **Theo Tâm trạng (Mood):** `Chill`, `Energy`, `Focus`, `Late Night`, `Melancholic`, `Workout`, `Romance`, `Party`
- **Theo Thể loại (Genre):** `Pop`, `V-Pop`, `Ballad`, `Indie`, `R&B`, `Hip-Hop`, `EDM`, `Lo-Fi`, `Rock`, `Jazz`
- **Làm mới (Remix):** Tạo lại loạt đề xuất mới dựa trên mode đang chọn.

### 🎧 3. Âm thanh Audiophile: Bit-Perfect · AutoMix · Crossfade
- **Bit-Perfect (`Cài đặt › Âm thanh`):**
  - Bỏ qua hoàn toàn EQ, Reverb, Stereo Crossfeed/Balance, Limiter, chuẩn hóa âm lượng, volume phần mềm và fade khi tạm dừng.
  - Tự động dò cấu hình phần cứng hỗ trợ để khớp `(channels, sample_rate)` (44.1 kHz / 48 kHz / Hi-Res nếu DAC hỗ trợ) và tạo lại mixer khi đổi tần số lấy mẫu.
  - Hiển thị trạng thái thực tế (`Khớp tần số phần cứng` hoặc `Tần số dùng chung + Bypass DSP`) trong Cài đặt và **Thông tin bài hát**.
- **AutoMix phong cách Spotify (`Cài đặt › Phát nhạc`):**
  - Phân tích outro và ước lượng nhịp BPM bằng energy/onset flux, tự tính độ dài chuyển bài động, cắt khoảng lặng đầu bài (`-46 dB`), hòa trộn equal-power sine/cosine và **cắt dải trầm bass-swap tại 140 Hz** để hai bài hòa mượt như DJ mà không bị ù bass.
- **Crossfade tuyến tính (`1–12 giây`):** Tùy chỉnh linh hoạt khi hết bài hoặc khi bấm Next.

### 💿 4. Lossless FLAC, Đổi luồng tức thì & Kiểm tra thông số
- **Thông tin bài hát (Song Info):** Xem rõ Codec (`FLAC`, `Opus`, `AAC`), bit depth, tần số kHz, chế độ định tuyến, host CDN, thời gian phân giải, tiến độ đệm buffer và trạng thái Bit-Perfect / AutoMix; cho phép đổi luồng phát ngay cả khi nhạc đang chạy.
- **Tải nhạc FLAC chuẩn:** Khi tải từ nguồn lossless, lưu ra đúng file `.flac` kèm ảnh bìa, metadata và lời bài hát LRC nhúng sẵn.
- **Full Buffer** giữ tối đa 256 MiB mỗi bài cho mọi định dạng. Ứng dụng tiếp tục tải khi tạm dừng và dùng tối đa 6 luồng cho các đoạn có thể tải độc lập. Khi tải tuần tự qua HTTP 200, ứng dụng chỉ dùng một phản hồi. Khi tua trong phần đã lưu, ứng dụng dùng lại dữ liệu trong RAM.
- **Tải trước thích ứng bài kế tiếp:** Khi bật tải trước hàng chờ, ứng dụng tải bài kế tiếp trong nền nếu bài đang phát có đủ bộ đệm, áp dụng cùng giới hạn dung lượng cho từng bài và tìm trước nguồn Extension của bài sau nữa. Tác vụ không còn phù hợp bị vô hiệu hóa khi hàng chờ hoặc nguồn thay đổi.
- **Bộ đệm bài kế tiếp:** Thông tin bài hát hiển thị tiến độ và dung lượng bộ đệm bài sắp phát khi có dữ liệu.

- **Tìm nguồn phát qua tiện ích (Extension Resolution).** Các yêu cầu tra cứu giống nhau chạy đồng thời dùng chung một kết quả. MusicKioku kiểm tra nguồn đủ điều kiện trước khi tra cứu thêm thông tin. Khi tải FLAC, ứng dụng không tự chuyển sang định dạng nén mất dữ liệu. [Cơ chế chọn nguồn](../architecture/EXTENSIONS.md#source-selection).

### 🧩 5. Kho Extension & Bảo mật dữ liệu

Khi cài mới bản có sẵn tiện ích, **Lossless FLAC** đứng đầu và **Aura Eclipse · Nuvola** đứng thứ hai. Cả hai đều bật. Bạn có thể đổi thứ tự trong **Settings → Extensions → Priority & extensions**. Smart Priority có thể điều chỉnh nguồn được thử trước. Kho mặc định chỉ hiện hai tiện ích này. Bạn vẫn có thể cài thêm thủ công hoặc từ kho tùy chỉnh.

- **Cài extension từ Git:** Bạn có thể thêm extension từ **GitHub, GitLab hoặc Codeberg** và sắp xếp thứ tự ưu tiên nguồn. Khi được phép, ứng dụng tự xác thực trong nền. Cửa sổ WebView2 chỉ mở khi bạn yêu cầu đăng nhập.
- **An toàn dữ liệu cá nhân:** Cookie Google & `sp_dc` Spotify được lưu trong **Windows Credential Manager / System Keyring**. Trên hệ Unix, ứng dụng có thể dùng tệp cục bộ chỉ chủ sở hữu có quyền truy cập khi Keyring không khả dụng. Dữ liệu runtime được lưu cục bộ và các thư mục dữ liệu được loại trừ bởi `.gitignore`.

<details>
<summary><b>🎨 Tính năng bổ sung</b></summary>

- **30 chủ đề giao diện.** Chọn các mẫu từ cộng đồng Better Lyrics hoặc tùy chỉnh qua `theme.conf`.
- **Lời bài hát karaoke.** Đồng bộ theo từng từ, tìm lời từ nhiều nguồn, xem phiên âm và bản dịch.
- **Nghe cùng nhau.** Đồng bộ nhạc trong phòng nghe chung tối đa 16 người.
- **Tích hợp trên máy tính.** Dùng Discord Rich Presence, ghi nhận lượt nghe qua Last.fm và ListenBrainz, điều khiển bằng phím tắt, khay hệ thống hoặc trình phát thu nhỏ. Có thể bật video nhạc và bỏ qua các đoạn do SponsorBlock đánh dấu.
- **Cá nhân hóa.** Chọn trong 10 biểu tượng ứng dụng và 21 ngôn ngữ giao diện.

</details>

---

## 📸 Ảnh chụp màn hình

<table>
  <tr>
    <td align="center" width="50%">
      <a href="../screenshots/youtube-music-home.png"><img src="../screenshots/youtube-music-home.png" alt="Trang chủ YouTube Music" width="100%"></a><br>
      <strong>📺 Trang chủ YouTube Music</strong>
    </td>
    <td align="center" width="50%">
      <a href="../screenshots/queue-mix-modes.png"><img src="../screenshots/queue-mix-modes.png" alt="Hàng chờ và chế độ mix" width="100%"></a><br>
      <strong>🔀 Hàng chờ và chế độ mix</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <a href="../screenshots/sound-bit-perfect.png"><img src="../screenshots/sound-bit-perfect.png" alt="Cài đặt âm thanh Bit-Perfect" width="100%"></a><br>
      <strong>🎧 Cài đặt âm thanh Bit-Perfect</strong>
    </td>
    <td align="center" width="50%">
      <a href="../screenshots/song-info-stream.png"><img src="../screenshots/song-info-stream.png" alt="Thông tin bài hát · Lossless FLAC" width="100%"></a><br>
      <strong>💿 Thông tin bài hát · Lossless FLAC</strong>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <a href="../screenshots/j-pop-playlist.png"><img src="../screenshots/j-pop-playlist.png" alt="Danh sách phát J-Pop" width="100%"></a><br>
      <strong>🎶 Danh sách phát J-Pop</strong>
    </td>
    <td align="center" width="50%">
      <a href="../screenshots/extension-store-pair.png"><img src="../screenshots/extension-store-pair.png" alt="Kho tiện ích" width="100%"></a><br>
      <strong>🧩 Kho tiện ích</strong>
    </td>
  </tr>
</table>

---

## Cài đặt

📥 Tải gói tương ứng với hệ điều hành tại **[MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku)**. Kiểm tra tên người phát hành `Akai-Sin` và nhãn **Latest** trước khi tải.

- 🪟 **Bộ cài Windows (`MusicKioku-Setup.exe`):** Cài cho người dùng hiện tại mà không cần quyền quản trị. Bộ cài tạo lối tắt trong Start Menu và có tùy chọn tạo lối tắt trên màn hình nền. Hỗ trợ `--silent` và `--uninstall`. Dữ liệu nằm tại `%APPDATA%\MusicKioku\data`.
- 📦 **Bản Portable Windows (`MusicKioku-Portable.zip`):** Giải nén và chạy `MusicKioku.exe`. Tệp `portable.txt` cho phép ứng dụng lưu cài đặt và bộ nhớ đệm trong thư mục `data/` bên cạnh tệp EXE.
- 🗂️ **Mã nguồn (`MusicKioku-Source.zip`):** Mã nguồn tại thời điểm đóng gói. Các cập nhật tài liệu sau đó nằm trên `main`.
- 🛡️ **Kiểm tra tính toàn vẹn (`SHA256SUMS.txt`):** Mã SHA-256 của tất cả gói ứng dụng và mã nguồn.

🐧 **Linux** (đã kiểm tra trên Ubuntu 24.04) — chạy `sudo apt install ./MusicKioku_amd64.deb` trên x64 hoặc thay tên tệp bằng `MusicKioku_arm64.deb` trên ARM64. Với bản portable, giải nén `MusicKioku-Portable-linux-x86_64.tar.gz` cho x64 hoặc `MusicKioku-Portable-linux-aarch64.tar.gz` cho ARM64, cài các thư viện trong README.txt rồi chạy `./musickioku` trong thư mục vừa giải nén.

🍎 **macOS** — dùng chung `MusicKioku-macOS.dmg` cho Apple Silicon và Intel. Mở tệp DMG rồi kéo MusicKioku.app vào Applications. Ứng dụng dùng chữ ký cục bộ và chưa được Apple công chứng. Gatekeeper có thể chặn khi mở. [Kiểm tra tệp tải về](../SECURITY.md#checking-linux-and-macos-downloads).

---

## 🪟 Cài đặt và cập nhật trên Windows

Pixel Midnight Memory là biểu tượng mặc định. Nếu bạn đã chọn biểu tượng khác trong **Cài đặt → Biểu tượng ứng dụng**, lựa chọn đó vẫn được giữ khi nâng cấp. Tiêu đề thanh bên và biểu tượng nhúng trong các tệp EXE vẫn dùng hình mèo pixel.

Bộ cài mặc định dùng thư mục `%LOCALAPPDATA%\MusicKioku` và lưu dữ liệu tại `%APPDATA%\MusicKioku\data`. Khi nâng cấp, bộ cài thử đổi tên các thư mục mặc định cũ từ `musickioku` thành `MusicKioku` tại chỗ. Bản Portable vẫn lưu dữ liệu trong thư mục `data` bên cạnh ứng dụng.

Hồ sơ mới bắt đầu ở mức âm lượng 100%. Khi nâng cấp, ứng dụng giữ mức âm lượng đã lưu. Ứng dụng chỉ ghi thông báo của mọi extension vào nhật ký, kể cả khi đang phát nhạc hoặc kiểm tra ngầm. Cửa sổ đăng nhập vẫn có thể mở khi bạn yêu cầu.

Trước khi cập nhật thủ công, hãy sao lưu hồ sơ và đóng MusicKioku. [So sánh SHA-256](../SECURITY.md#checking-windows-downloads) của bộ cài với dòng tương ứng trong `SHA256SUMS.txt` của cùng bản phát hành. Nếu không khớp, đừng chạy bộ cài. Xem [kết quả kiểm thử](../development/PROGRESS.md) và [lịch sử phát hành](../STATUS.md).

---

## 🔧 Tự biên dịch từ mã nguồn

Dùng bản sao kho Git với [Rust GNU và MSYS2 UCRT64 trên Windows](../operations/ENVIRONMENT.md). Chạy các lệnh sau từ thư mục gốc của kho.

Chạy `cargo xtask check-docs` để kiểm tra tài liệu và `cargo test --locked --manifest-path xtask/Cargo.toml` để kiểm thử [bộ công cụ Rust](../operations/BUILD.md#rust-maintenance-tools).

```powershell
$env:MSYS_BIN = "C:\msys64\ucrt64\bin"
$env:PATH = "$env:MSYS_BIN;$env:PATH"
cargo test --locked
if ($LASTEXITCODE) { throw "Tests failed" }
cargo fetch --locked --manifest-path installer_win/Cargo.toml
if ($LASTEXITCODE) { throw "Installer dependencies unavailable" }
.\scripts\package-win.ps1 -MsysBin $env:MSYS_BIN
```

[Tập lệnh đóng gói](../../scripts/package-win.ps1) tạo bộ cài, ZIP di động và ZIP mã nguồn trong `dist/`. Gói mã nguồn lấy từ Git HEAD. Để đóng gói kèm tiện ích, xem [hướng dẫn đóng gói](../operations/BUILD.md).

Nếu bật hỗ trợ Last.fm, quá trình biên dịch sẽ đọc hai biến môi trường `YTM_LASTFM_API_KEY` và `YTM_LASTFM_API_SECRET`.

---

## 🔒 Bảo mật & Quyền riêng tư

- Ứng dụng không thu thập số liệu sử dụng và không đóng gói tài khoản cá nhân.
- Phiên đăng nhập Google và Spotify dùng kho thông tin xác thực của hệ điều hành. Trên hệ Unix, nếu kho này không khả dụng, ứng dụng có thể lưu phiên trong tệp không mã hóa mà chỉ chủ sở hữu có quyền đọc và ghi (`0600`).
- Cài đặt tiện ích nằm trong `storage.json`. [Quy tắc loại trừ của Git](../../.gitignore) giúp giữ dữ liệu cá nhân và tệp nhật ký ngoài kho mã nguồn.
- Xem [chính sách bảo mật](../SECURITY.md) và [quyền riêng tư](../legal/PRIVACY.md).

---

## 🤝 Đóng góp và dịch thuật

Xem [bản đồ tài liệu](../../AGENTS.md), [quy trình phát triển](../agent/WORKFLOW.md) và [lịch sử phát hành](../development/CHANGELOG.md).

- [Hướng dẫn đóng góp](../CONTRIBUTING.md) trình bày cách kiểm thử, chạy Clippy và gửi pull request.
- [Hướng dẫn dịch thuật](../development/TRANSLATING.md) mô tả cách cập nhật các tệp Fluent trong [locales/](../../locales/).

---

## 📜 Giấy phép & Ghi nhận

- Phát hành theo giấy phép **[GNU General Public License v3.0 (`GPL-3.0-only`)](../../LICENSE)**.
- Thông tin bản quyền và ghi nhận đóng góp: xem [`NOTICE.md`](../legal/NOTICE.md).
- Công nghệ sử dụng: `egui`, `rodio`, `Symphonia`, `rquickjs`, `wry`, `yt-dlp/ejs`, `SongRec` và `Better Lyrics`.
- Đây là client không chính thức, không liên kết với YouTube, Google hay Spotify.
