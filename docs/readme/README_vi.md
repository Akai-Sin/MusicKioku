<div align="center">
  <img src="../../assets/icon/icon.png" alt="Linh vật mèo pixel đeo tai nghe của MusicKioku" width="108">
  <h1>MusicKioku</h1>
  <p><strong>Trạng thái</strong> · Đã phát hành bản chính thức, đang phát triển</p>
  <hr>
  <p><strong>Trình phát nhạc native cho YouTube Music &amp; Spotify hỗ trợ Bit-Perfect Audio, AutoMix &amp; Lossless FLAC.</strong></p>
  <p>Viết bằng Rust với <code>egui</code> và <code>rodio</code> — không dùng Electron, khớp sample-rate phần cứng trực tiếp, Queue Mix thông minh và kho Extension cài từ Git.</p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases"><img src="https://img.shields.io/badge/Ph%C3%A1t%20h%C3%A0nh-MusicKioku-2563eb?style=flat-square" alt="Phát hành mới nhất"></a>
    <img src="https://img.shields.io/badge/Spotify-T%C3%ADch%20h%E1%BB%A3p%20Native-1db954?style=flat-square&logo=spotify&logoColor=white" alt="Spotify Native">
    <img src="https://img.shields.io/badge/%C3%82m%20thanh-Bit--Perfect%20%C2%B7%20AutoMix%20%C2%B7%20FLAC-7c3aed?style=flat-square" alt="Bit-Perfect, AutoMix, FLAC">
    <img src="https://img.shields.io/badge/N%E1%BB%81n%20t%E1%BA%A3ng-Windows%20x64-0078d4?style=flat-square" alt="Windows x64">
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/Gi%E1%BA%A5y%20ph%C3%A9p-GPL--3.0-f59e0b?style=flat-square" alt="GPL-3.0"></a>
    <img src="https://img.shields.io/badge/Rust-2024%20Edition-dea584?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  </p>

  <p>
    <a href="../../README.md">English</a> ·
    <strong>Tiếng Việt</strong>
  </p>

  <p>
    <a href="https://github.com/Akai-Sin/MusicKioku/releases"><img src="https://img.shields.io/badge/T%E1%BA%A2I_V%E1%BB%80-C%C3%A0i_%C4%91%E1%BA%B7t-2563eb?style=for-the-badge" alt="Tải về"></a>
    <a href="#tính-năng-nổi-bật"><img src="https://img.shields.io/badge/T%C3%8DNH_N%C4%82NG-Kh%C3%A1m_ph%C3%A1-16a34a?style=for-the-badge" alt="Tính năng"></a>
    <a href="#hình-ảnh-demo"><img src="https://img.shields.io/badge/DEMO-%E1%BA%A2nh_giao_di%E1%BB%87n-7c3aed?style=for-the-badge" alt="Ảnh demo"></a>
    <a href="#tự-biên-dịch-từ-mã-nguồn"><img src="https://img.shields.io/badge/BUILD-M%C3%A3_ngu%E1%BB%93n-ea580c?style=for-the-badge" alt="Build từ mã nguồn"></a>
  </p>
</div>

<p align="center">
  <img src="../screenshots/hero-demo.png" alt="Giao diện chính MusicKioku đang phát nhạc cùng lời bài hát và bộ chuyển đổi YouTube Music / Spotify" width="100%">
</p>

---

## Mục lục

- [Tổng quan tính năng](#tổng-quan-tính-năng)
- [Tính năng nổi bật](#tính-năng-nổi-bật)
- [Hình ảnh Demo](#hình-ảnh-demo)
- [Cài đặt](#cài-đặt)
- [Cài đặt và cập nhật trên Windows](#cài-đặt-và-cập-nhật-trên-windows)
- [Tự biên dịch từ mã nguồn](#tự-biên-dịch-từ-mã-nguồn)
- [Bảo mật &amp; Quyền riêng tư](#bảo-mật--quyền-riêng-tư)
- [Giấy phép &amp; Ghi nhận](#giấy-phép--ghi-nhận)

---

## Tổng quan tính năng

| Tính năng | Mô tả |
| --- | --- |
| Giao diện & Audio Engine bằng Rust (`egui` + `rodio`) | Ứng dụng desktop native, không dùng Electron |
| YouTube Music Feed, Thư viện, Uploads & Radio | Tích hợp trực tiếp |
| **Không gian đa nền tảng (`YouTube \| Spotify`)** | **Spotify Home, Thư viện, Tìm kiếm tách riêng, Thả tim & Tạo Playlist thật** |
| **Đề xuất bài tiếp theo bên Spotify** | Tự động nạp **Spotify Radio / Mix** vào hàng chờ khi chọn bài ở Search/Home |
| **Chế độ Mix trong Hàng chờ (Up Next)** | **Similar · AI Mix · Artist · Album · Mood · Genre · Remix** |
| **Chế độ Bit-Perfect Audio** | **Bypass toàn bộ DSP + khớp sample-rate phần cứng** kèm hiển thị thông số trực tiếp |
| **Spotify-style AutoMix & Crossfade** | **AutoMix** (ước lượng BPM, cắt lặng `-46 dB`, equal-power sine/cosine & **DJ bass-swap 140 Hz**) + Crossfade 1–12s |
| **Tải & Phát Lossless FLAC đa nguồn** | Định tuyến nguồn lossless đa luồng, tải file **`.flac` chuẩn container** & đổi luồng khi đang phát |
| **Kiểm tra thông số luồng (Song Info)** | Hiển thị **Codec, bit depth, kHz, routing mode, thanh tiến độ buffer & trạng thái Bit-Perfect/AutoMix** |
| **Kho Extension từ Git Repo** | Thêm extension trực tiếp từ link **GitHub / GitLab / Codeberg** & sắp xếp độ ưu tiên nguồn |
| **Tải trước thích ứng bài kế tiếp** | Tải trước toàn bộ khi điều kiện cho phép, ưu tiên bài đang phát và tìm trước nguồn Extension |

---

## Tính năng nổi bật

### 1. Trải nghiệm đa nền tảng: YouTube Music & Spotify tách biệt
- **Tiêu đề thanh bên.** Khi mở rộng thanh bên, bạn luôn thấy mèo pixel và tên MusicKioku phía trên hai nút YouTube và Spotify. Nhấn vào mèo hoặc tên ứng dụng để về trang chủ của dịch vụ đang chọn.
- **Chuyển nhanh giữa 2 nền tảng (`YouTube | Spotify`):** Khi đứng ở tab YouTube Music, tìm kiếm và thao tác thuộc về YouTube Music; khi chuyển sang Spotify, Trang chủ, Thư viện, Tìm kiếm, nút Thả tim (Liked Songs) và Tạo Playlist đều đồng bộ trực tiếp với tài khoản Spotify của bạn (hỗ trợ hiển thị avatar tài khoản).
- **Cơ chế Next bài / Đề xuất chuẩn Spotify:** Chọn một bài hát đơn lẻ ở trang Tìm kiếm hoặc Trang chủ Spotify sẽ phát ngay bài đó và tự động nạp các bài tương tự vào **Tiếp theo (Up Next)** thay vì nhét các kết quả search còn lại vào hàng chờ; chọn phát Album/Playlist vẫn giữ danh sách kèm nối Autoplay khi hết list.

### 2. Chế độ Mix bài ngay trong Hàng chờ (Up Next)
Tùy biến hàng chờ chỉ bằng một cú bấm cho cả **Spotify** và **YouTube Music**:
- **Tương tự (Similar)** · **AI Mix** · **Theo nghệ sĩ (Artist)** · **Theo album (Album)**
- **Theo Tâm trạng (Mood):** `Chill`, `Energy`, `Focus`, `Late Night`, `Melancholic`, `Workout`, `Romance`, `Party`
- **Theo Thể loại (Genre):** `Pop`, `V-Pop`, `Ballad`, `Indie`, `R&B`, `Hip-Hop`, `EDM`, `Lo-Fi`, `Rock`, `Jazz`
- **Làm mới (Remix):** Tạo lại loạt đề xuất mới dựa trên mode đang chọn.

### 3. Âm thanh Audiophile: Bit-Perfect · AutoMix · Crossfade
- **Bit-Perfect (`Cài đặt › Âm thanh`):**
  - Bỏ qua hoàn toàn EQ, Reverb, Stereo Crossfeed/Balance, Limiter, chuẩn hóa âm lượng, volume phần mềm và fade khi tạm dừng.
  - Tự động dò cấu hình phần cứng hỗ trợ để khớp `(channels, sample_rate)` (44.1 kHz / 48 kHz / Hi-Res nếu DAC hỗ trợ) và tạo lại mixer khi đổi tần số lấy mẫu.
  - Hiển thị trạng thái thực tế (`Khớp tần số phần cứng` hoặc `Tần số dùng chung + Bypass DSP`) trong Cài đặt và **Thông tin bài hát**.
- **AutoMix phong cách Spotify (`Cài đặt › Phát nhạc`):**
  - Phân tích outro và ước lượng nhịp BPM bằng energy/onset flux, tự tính độ dài chuyển bài động, cắt khoảng lặng đầu bài (`-46 dB`), hòa trộn equal-power sine/cosine và **cắt dải trầm bass-swap tại 140 Hz** để hai bài hòa mượt như DJ mà không bị ù bass.
- **Crossfade tuyến tính (`1–12 giây`):** Tùy chỉnh linh hoạt khi hết bài hoặc khi bấm Next.

### 4. Lossless FLAC, Đổi luồng tức thì & Kiểm tra thông số
- **Thông tin bài hát (Song Info):** Xem rõ Codec (`FLAC`, `Opus`, `AAC`), bit depth, tần số kHz, chế độ định tuyến, host CDN, thời gian phân giải, tiến độ đệm buffer và trạng thái Bit-Perfect / AutoMix; cho phép đổi luồng phát ngay cả khi nhạc đang chạy.
- **Tải nhạc FLAC chuẩn:** Khi tải từ nguồn lossless, lưu ra đúng file `.flac` kèm ảnh bìa, metadata và lời bài hát LRC nhúng sẵn.
- **Tải trước thích ứng bài kế tiếp:** Khi bật tải trước hàng chờ, ứng dụng tải bài kế tiếp trong nền nếu bài đang phát có đủ bộ đệm, giữ tối đa 256 MiB dữ liệu tải trước và tìm trước nguồn Extension của bài sau nữa. Tác vụ không còn phù hợp bị vô hiệu hóa khi hàng chờ hoặc nguồn thay đổi.
- **Bộ đệm bài kế tiếp:** Thông tin bài hát hiển thị tiến độ và dung lượng bộ đệm bài sắp phát khi có dữ liệu.

### 5. Kho Extension & Bảo mật dữ liệu
- **Cài extension từ Git:** Bạn có thể thêm extension từ **GitHub, GitLab hoặc Codeberg** và sắp xếp thứ tự ưu tiên nguồn. Khi được phép, ứng dụng tự xác thực trong nền. Cửa sổ WebView2 chỉ mở khi bạn yêu cầu đăng nhập.
- **An toàn dữ liệu cá nhân:** Cookie Google & `sp_dc` Spotify được lưu trong **Windows Credential Manager / System Keyring**. Trên hệ Unix, ứng dụng có thể dùng tệp cục bộ chỉ chủ sở hữu có quyền truy cập khi Keyring không khả dụng. Dữ liệu runtime được lưu cục bộ và các thư mục dữ liệu được loại trừ bởi `.gitignore`.

---

## Hình ảnh Demo

<p align="center">
  <img src="../../assets/sidebar-cat.png" width="32" height="32" align="middle" alt="Pixel Midnight Memory"> <strong>MusicKioku</strong>
</p>

Pixel Midnight Memory là biểu tượng mặc định. Nếu bạn đã chọn biểu tượng khác trong **Cài đặt → Biểu tượng ứng dụng**, lựa chọn đó vẫn được giữ khi nâng cấp. Tiêu đề thanh bên và biểu tượng nhúng trong các tệp EXE vẫn dùng hình mèo pixel.

<details>
<summary>Ảnh từ bản trước · Một số ảnh vẫn hiển thị logo Spotify ở vị trí nay là MusicKioku</summary>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/spotify-home.png" alt="Trang chủ Spotify, Tìm kiếm và Đề xuất Radio" width="100%"><br>
      <sub><b>Spotify Home, Tìm kiếm &amp; Đề xuất bài tiếp theo</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/queue-mix-modes.png" alt="Các chế độ Mix trong Hàng chờ Up Next" width="100%"><br>
      <sub><b>Queue Mix Modes (AI Mix, Artist, Album, Mood, Genre)</b></sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-bitperfect-automix.png" alt="Cài đặt Bit-Perfect và AutoMix" width="100%"><br>
      <sub><b>Bit-Perfect Audio &amp; AutoMix / Crossfade</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/song-info-stream.png" alt="Thông tin bài hát và đổi luồng phát" width="100%"><br>
      <sub><b>Song Info &amp; Đổi luồng khi đang phát</b></sub>
    </td>
  </tr>
  <tr>
    <td align="center" colspan="2">
      <img src="../screenshots/extension-store.png" alt="Kho Extension và ưu tiên nguồn Lossless" width="60%"><br>
      <sub><b>Kho Extension từ link Repo Git &amp; Độ ưu tiên nguồn</b></sub>
    </td>
  </tr>
</table>

</details>

---

## Cài đặt

Các bản cài đặt dựng sẵn được phát hành tại trang **[GitHub Releases](https://github.com/Akai-Sin/MusicKioku/releases)**:

- **Bộ cài Windows (`MusicKioku-Setup.exe`):** Cài cho user hiện tại không cần quyền Admin, hỗ trợ Start Menu / Desktop shortcut, gỡ cài đặt sạch qua Windows Settings (`--silent`, `--uninstall`), dữ liệu lưu tại `%APPDATA%\MusicKioku\data`.
- **Bản Portable Windows (`MusicKioku-Portable.zip`):** Giải nén ra bất kỳ đâu và chạy `MusicKioku.exe`; lưu toàn bộ cấu hình và cache ngay trong thư mục `data/` đi kèm (`portable.txt`).
- **Mã nguồn (`MusicKioku-Source.zip`):** Mã nguồn của bản phát hành.
- **Kiểm tra tính toàn vẹn (`SHA256SUMS.txt`):** Danh sách checksum SHA-256 của các gói phát hành.

Hiện tại bản phát hành dựng sẵn dành cho Windows x64. Linux và macOS vẫn có mã nguồn và CI đa nền tảng, nhưng chưa có gói cài đặt trong bản phát hành này.

---

## Cài đặt và cập nhật trên Windows

Bộ cài mặc định dùng thư mục `%LOCALAPPDATA%\MusicKioku` và lưu dữ liệu tại `%APPDATA%\MusicKioku\data`. Khi nâng cấp, bộ cài thử đổi tên các thư mục mặc định cũ từ `musickioku` thành `MusicKioku` tại chỗ. Bản Portable vẫn lưu dữ liệu trong thư mục `data` bên cạnh ứng dụng.

Hồ sơ mới bắt đầu ở mức âm lượng 100%. Khi nâng cấp, ứng dụng giữ mức âm lượng đã lưu. Ứng dụng chỉ ghi thông báo của mọi extension vào nhật ký, kể cả khi đang phát nhạc hoặc kiểm tra ngầm. Cửa sổ đăng nhập vẫn có thể mở khi bạn yêu cầu.

Để cập nhật, hãy sao lưu dữ liệu, đóng ứng dụng và tải bộ cài từ [GitHub Releases](https://github.com/Akai-Sin/MusicKioku/releases/latest). So sánh SHA-256 với tệp `SHA256SUMS.txt` của cùng đợt phát hành. Xem [kết quả kiểm thử hiện tại](../development/PROGRESS.md) và [lịch sử kiểm thử](../STATUS.md). Xem thêm [hướng dẫn cho AI Agent](../../AGENTS.md) và [lịch sử phát hành](../development/CHANGELOG.md).

---

## Tự biên dịch từ mã nguồn

Yêu cầu **[Rust](https://rustup.rs)** (`x86_64-pc-windows-gnu`) và **[MSYS2](https://www.msys2.org/)** (UCRT64 tại `C:\msys64\ucrt64\bin`).

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;$env:PATH"

cargo test --locked
cargo fetch --locked --manifest-path installer_win/Cargo.toml
.\scripts\package-win.ps1
```

Chạy từ thư mục gốc của kho Git. Bộ cài và bản Portable nằm trong `dist/`. Để đóng gói kèm extension, xem [hướng dẫn build](../CONTRIBUTING.md).

---

## Bảo mật & Quyền riêng tư

- Không thu thập telemetry hay analytics; không chứa sẵn mật khẩu, cookie hay token người dùng trong mã nguồn.
- Xem chi tiết tại [`SECURITY.md`](../SECURITY.md) và [`PRIVACY.md`](../legal/PRIVACY.md).

---

## Giấy phép & Ghi nhận

- Phát hành theo giấy phép **[GNU General Public License v3.0 (`GPL-3.0-only`)](../../LICENSE)**.
- Thông tin bản quyền và ghi nhận đóng góp: xem [`NOTICE.md`](../legal/NOTICE.md).
- Công nghệ sử dụng: `egui`, `rodio`, `Symphonia`, `rquickjs`, `wry`, `Better Lyrics`.
- Đây là client không chính thức, không liên kết với YouTube, Google hay Spotify.
