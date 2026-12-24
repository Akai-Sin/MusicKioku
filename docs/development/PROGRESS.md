# Desktop progress

Entries are newest first. Each checkpoint describes its own revision. See [tasks](TASKS.md) for current work and [release history](CHANGELOG.md) for published builds.

## Release 21

**24 December 2026 · Windows x64 · Refined sidebar optical alignment**

[Release #21](https://github.com/Akai-Sin/MusicKioku/actions/runs/51533446613) completed at 07:31:55 UTC and updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place at [`313147e1ab420d72e46b45b06af593e48e150f69`](https://github.com/Akai-Sin/MusicKioku/commit/313147e1ab420d72e46b45b06af593e48e150f69). The release ID `494790812` and author `Akai-Sin` (user ID `199075679`) remain unchanged. This is the Latest public release, not a draft or prerelease. The stable tag points to the build commit, incorporating [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) and the six refreshed native README screenshots, including the actual local FLAC Song Info capture.

Windows passed 949 application tests with zero failures and 48 ignored; the revised mascot geometry regression passed. All four installer tests passed. The publisher verified the stable tag and all four assets. The [Windows release archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51533446613/artifacts/17746349228) was independently downloaded and matched SHA-256 `8eef8aa5dcba0107fcc8af17d457f7ffee5212a5645314b0c246422dee2c75da`. The build pinned extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`.

- Both the installer and portable executable have x64 PE headers. Both public ZIP archives passed CRC checks. The portable archive has 14 entries, including eight extension files across four manifests. `BUILD.txt` identifies the exact application and extension revisions.
- The source ZIP contains 1,299 entries, identifies the exact release commit and contains the three-point mascot geometry change, updated documentation and gallery.
- All four downloaded public asset byte streams matched their corresponding files inside the verified CI archive and GitHub's reported digests. The manifest matched all three package checksums. The first source download was incomplete; a full retry matched the advertised 13,688,578-byte length, checksum and CI copy, and passed CRC validation. This was a resolved transfer problem, not a release file defect.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `2f9768e2e1900fa6356f6b5fb475c56690b13ccdfe00419153ee19f45b545d50` |
| MusicKioku-Portable.zip | `7cdd233be2ae336d95f103e94b9fe3ec38b7d829707a08ee0d7ca7c6f7434a73` |
| MusicKioku-Source.zip | `1b1851e150cc0807e753515f39e3c829875dd224335d8994fc6b75519b275d02` |
| SHA256SUMS.txt | `619a478047743a36c33426d150e1f08aa1e9b639141585f2fdc34fb9c90aab7c` |

The owner approved the native preview captures and explicitly authorized merging and publication. A separate manual Windows runtime review of PR #23 or the final built executables was not reported. The Linux capture and local FLAC test do not establish Windows runtime or live provider behavior. This publication record was added after the build and is not included in the released source ZIP.

## 2026-12-24 · Sidebar mascot alignment refinement and native README captures

The owner approved the final screenshot preview, explicitly requested merging [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) and separately authorized updating the official release on 24 December 2026. The change merged at [`f0c1ed0bc6746139eff82ff2a1e9f411db1025f6`](https://github.com/Akai-Sin/MusicKioku/commit/f0c1ed0bc6746139eff82ff2a1e9f411db1025f6). Only `src/ui/shell.rs` changed: the paint rectangle is raised three logical points above the original layout, two more than Release #20. The 32-point layout, artwork, horizontal gap, text, home hit target, fade and both service selections stay unchanged.

| Stage | Revision | Verified result |
| --- | --- | --- |
| [CI #97](https://github.com/Akai-Sin/MusicKioku/actions/runs/51525417129) | `0d77ba68ea5c02449ce788ae02fe707fa52474a7` | Windows 949, Ubuntu 948, macOS 942 passed; zero failures and 48 ignored each. The revised geometry regression passed on all three platforms. Ubuntu passed 12 offline publisher tests, and the Windows preview job passed 949 application tests plus four installer tests. |
| [Post-merge CI #98](https://github.com/Akai-Sin/MusicKioku/actions/runs/51532117097) | `f0c1ed0bc6746139eff82ff2a1e9f411db1025f6` | Windows 949, Ubuntu 948, macOS 942 passed; zero failures and 48 ignored each. The revised geometry regression passed on all three platforms; all 12 offline publisher tests passed on Ubuntu. The branch-only Windows preview installer was skipped on main. |

The [Windows preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51525417129/artifacts/17744958044) has GitHub-reported SHA-256 `81cbe237573fc4c133f4830efab16231d80a6a9f3ef1967558557f0c2cd412c5`. The user approved the native preview images; no separate manual Windows runtime confirmation was reported for this revision.

**Native visual evidence.** Six full-window PNGs were freshly captured from the locked PR #23 native build on Debian 13 Linux with Rust 1.100.1, Xvfb and Mesa llvmpipe, using the existing `YTM_SCRIPT` framebuffer hook at 125% scale, 1570 × 1110. The exact captures below replace the README gallery in both languages. The hero is byte-identical to the previous native capture because the Now Playing overlay hides the sidebar; the five other files have changed.

| Capture | Native view | SHA-256 |
| --- | --- | --- |
| [hero-demo.png](../screenshots/hero-demo.png) | JANE DOE, Now Playing and Japanese display sample | `b2bd0f8451d027a63d97355e42501a7e1a1c0e1fbede1278458eba590c969642` |
| [youtube-music-home.png](../screenshots/youtube-music-home.png) | YouTube Music Home | `0a5c9932d48d7c75169f6dc0f6f6e71e475691d5e43ce973ed5d68a363facb9c` |
| [queue-mix-modes.png](../screenshots/queue-mix-modes.png) | Up Next and queue mix modes | `e8d1d91b12468041a9dbfea3f28db217b73721827e5edbe4be18d6dd248024cf` |
| [audio-bitperfect-automix.png](../screenshots/audio-bitperfect-automix.png) | Playback settings | `ad0ac513c4ebf45cac4aacf837e6789d4f64f7609793421006212e1cec5695d2` |
| [song-info-stream.png](../screenshots/song-info-stream.png) | fragrance by Mahiru, live local stream telemetry | `c4d53aa4f3b6105184a53b88d331d4b2e56451f052d29fa606296f0b3fc18813` |
| [extension-store.png](../screenshots/extension-store.png) | Installed extensions | `9bf5649cf14135d56d070ffb05f7c7d0969f85832f47f294174df8fb67ec87b0` |

The five views other than Song Info use offline image-only metadata and paused sample sessions. The actual Song Info was captured using an owner-authorized FLAC file served from a local compatible HTTPS fixture through the unchanged bundled Lossless FLAC extension pinned at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The application reports 24-bit/48 kHz stereo, 1855 kbps, Pinned Balanced (~576 KiB), and 100% downloaded (183/183, 45.6 MB). The local endpoint served 52 real ranges spanning the entire 47,772,854 bytes. Host and latency describe this local test, not a live provider. Only the approved screenshot was committed; no audio file or private runtime data was included. See [capture details](../architecture/UI_UX.md#readme-screenshots).

At this pre-publication checkpoint, Release #20 still supplied the official downloads. The separately authorized publication then completed as [Release #21](#release-21).

## 2026-12-24 · Native README screenshot refresh

The six full-window README PNGs were recaptured directly from the native application at [`1d5c25ab25167dde31315ded90fed7b2498a7bac`](https://github.com/Akai-Sin/MusicKioku/commit/1d5c25ab25167dde31315ded90fed7b2498a7bac), after the sidebar mascot optical alignment. The locked application build completed on Debian 13 Linux. The existing `YTM_SCRIPT` framebuffer capture hook saved each image at 1570 × 1110 pixels (125% scaling); all six were visually checked. They share the default theme and use disposable signed-out profiles, cached J-pop metadata and album-cover images, paused local sample sessions and no protected song lyrics, streamed audio or live account data. The eight installed extension files (including four manifests) match the pinned extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`.

| Capture | Native view |
| --- | --- |
| [hero-demo.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/hero-demo.png) | JANE DOE, Now Playing and Japanese display sample |
| [youtube-music-home.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/youtube-music-home.png) | YouTube Music Home |
| [queue-mix-modes.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/queue-mix-modes.png) | Up Next and queue mix modes |
| [audio-bitperfect-automix.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/audio-bitperfect-automix.png) | Playback settings |
| [song-info-stream.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/song-info-stream.png) | Song Info and source selection |
| [extension-store.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/extension-store.png) | Installed extensions |

At this historical checkpoint, both READMEs pointed to these captures. The table links are pinned to that gallery revision; later captures supersede them. No application code, release tag or published assets changed. See [UI capture details](../architecture/UI_UX.md#readme-screenshots); this is documentation verification, not a new Windows runtime or streaming test.

## Release 20

**24 December 2026 · Windows x64 · Sidebar mascot optical alignment**

[Release #20](https://github.com/Akai-Sin/MusicKioku/actions/runs/51514106547) updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place at [`c596e1af1bcca207285e287b44e31038f5a80eca`](https://github.com/Akai-Sin/MusicKioku/commit/c596e1af1bcca207285e287b44e31038f5a80eca). Release ID `494790812` and author `Akai-Sin` (user ID `199075679`) were unchanged. The release is Latest, not a draft or prerelease; the stable tag resolves to the build commit. The build incorporates the approved [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22) and its synchronized documentation.

Windows passed 949 application tests with zero failures and 48 ignored, including the new mascot geometry regression. All four installer tests passed. The [Windows release archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51514106547/artifacts/17738838688) matched SHA-256 `7d8149fa571de9e4b58be3e0429d5daf02605c8c57abfecb39bfccfe71a00982`.

- Both executables are x64 PE binaries and contain all seven approved icon sizes. All 13 installer payload files match the portable package.
- All eight bundled extension files match the pinned extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`.
- Both ZIPs passed CRC checks. The source ZIP comment identifies the exact release commit; its 1,172 Git blobs match the checked-in source and include both README languages and the native Linux [sidebar close-up](../screenshots/sidebar-brand.png), SHA-256 `75694a6cfbe2e0f01e585acc789a0a4c8fff3aae713ef8a229e118c2f30fcaba`.
- All four downloaded assets matched GitHub's reported digests and the package manifest where applicable. SHA-256 verification is recorded below.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `610b99cd3866b2c6494abfceb85189c7a0efcd31c8b1eb9bf9a1a3148d48d837` |
| MusicKioku-Portable.zip | `88812d2f600535d68e297978983f515deb6450c6149391e2bf0e20a30459bab9` |
| MusicKioku-Source.zip | `80188ba6d6ceb79f866ecde62d40d861f1ebb3b83ed7f08951a75144742a8e93` |
| SHA256SUMS.txt | `466fb10aab130f34f386094b8acdbc107a0034115aa4d335d8584d9e3ceb8fda` |

The owner confirmed successful real Windows testing of the PR #22 preview before approving publication. The final release was rebuilt and its files checked independently, but a separate manual runtime review of the final Windows executables was not performed. This publication record was added after the build and is not included in the released source ZIP.

## 2026-12-24 · Sidebar mascot optical alignment

The owner confirmed successful real Windows testing of [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22) and separately approved merging and updating the stable release on 24 December 2026. The PR was merged into `main` at [`ae2a4a5e98a410aa7a267631b32442393e7b7217`](https://github.com/Akai-Sin/MusicKioku/commit/ae2a4a5e98a410aa7a267631b32442393e7b7217). Only `src/ui/shell.rs` changed: the approved mascot moves up one logical point at paint time while its square layout, wordmark spacing, artwork, click target and shared service behavior stay unchanged. The geometry regression test verifies the offset, dimensions and horizontal position.

| Stage | Revision | Verified result |
| --- | --- | --- |
| [CI #95](https://github.com/Akai-Sin/MusicKioku/actions/runs/51502589393) | `e8577ceacc0d7dff220f57e4256f4d0a1dd0d4f8` | Windows passed 949 tests, Ubuntu 948 and macOS 942. Zero failures and 48 ignored on each. The new geometry test passed on all three platforms. Ubuntu passed all 12 offline publisher tests and Windows preview packaging passed all four installer tests. |
| [Post-merge CI #96](https://github.com/Akai-Sin/MusicKioku/actions/runs/51512301019) | `ae2a4a5e98a410aa7a267631b32442393e7b7217` | Windows passed 949 tests, Ubuntu 948 and macOS 942. Zero failures and 48 ignored on each. The new geometry test passed on all three platforms and Ubuntu passed 12 offline publisher tests. The branch-only preview installer was skipped on `main`. |

The [Windows preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/51502589393/artifacts/17735568456) used extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. GitHub reported the archive digest below. The preview workflow verified the package checksums, both x64 PE headers and all 13 installer payload files against the portable package.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `06e18f7ec60474881cfc0712857dd75cf392372c925796e16826fe2d98697f59` |
| MusicKioku-Setup.exe | `4dfece66b6505bbd13f28a633f96f42a444fb38efdf8a5f63c12335e8cec6ebe` |
| MusicKioku-Portable.zip | `114610b2c06e2ffc57a286a502252a00d71a5fee7ae649865794ceedcce1e800` |

**Native visual verification.** The exact preview head and its parent `2d43d42123ad700fd2c3d21540f597fd1350141b` were built separately on Debian 13 Linux x86_64 with Rust 1.100.1, the locked dependencies and a debug profile. The native app ran on Xvfb with Mesa llvmpipe OpenGL 4.5. The 1200 × 780 framebuffers were captured by the application's `YTM_SCRIPT` hook in fresh, signed-out profiles with output muted and service requests blocked by a loopback proxy. The 219 × 45 [corrected header](../screenshots/sidebar-brand.png) is an unscaled pixel crop, not a simulated UI. The header matched pixel-for-pixel between YouTube and Spotify; comparing with the parent build, only pixels in the mascot region changed and the best match was a one-pixel upward translation. The menu and wordmark were pixel-identical. This capture does not establish playback, service access, hardware-accelerated rendering or any Windows behavior. Separately, the owner reported real Windows testing of the preview was satisfactory on 24 December; details of individual manual checks were not independently observed.

At this pre-publication checkpoint, Release #19 was still the official download. The separately authorized publication then completed as [Release #20](#release-20), following the [owner publication procedure](../operations/RELEASE.md).

## Release 19

**23 December 2026 · Publisher verification**

The owner authorized reissuing build #19. [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) is now marked Latest under `Akai-Sin` (release ID `494790812`). The tag still points to `8aff6d9d9d63b33038083644eb1830e475c09b14`. The description matched after normalizing line endings. All four download URLs and SHA-256 digests matched the previous release. No rebuild was needed.

[Publisher maintenance](https://github.com/Akai-Sin/MusicKioku/commit/1f81e184458f492d4a5cd1926eaad877b215f08a) disabled automatic release creation by the bot. All 12 offline release tests passed locally. [CI #94](https://github.com/Akai-Sin/MusicKioku/actions/runs/51367939990) passed on Windows, Ubuntu and macOS. The preview installer job was skipped on main.

**23 December 2026 · README captures on main**

The [README gallery](https://github.com/Akai-Sin/MusicKioku/commit/3d749f0c8d948d0eecd7fe4b1601f8c14e0ff2b5) update replaced all six PNGs after the build. Both languages use the same Linux captures with the default theme, sample data and Apple Music artwork. The source ZIP below retains the previews from the original build. The later gallery and publisher checks are on `main`. Neither change altered the Windows binaries.

**23 December 2026 · Windows x64 · Pixel Midnight Memory**

[PR #21](https://github.com/Akai-Sin/MusicKioku/pull/21) updated the desktop app, installer, sidebar, classic badge and web assets using the approved 1254 × 1254 PNG. Both README headers use the default icon. Four of the six previews show the sidebar and received the same artwork.

| Stage | Revision | Verified result |
| --- | --- | --- |
| Merge and [CI #93](https://github.com/Akai-Sin/MusicKioku/actions/runs/51305159149) | [`fb76c7feae0198b521943d63182a5b4bb3fe1907`](https://github.com/Akai-Sin/MusicKioku/commit/fb76c7feae0198b521943d63182a5b4bb3fe1907) | Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform ignored 48 tests. Ubuntu also passed 10 offline publication tests. The preview installer job was skipped on `main`. |
| [Release #19](https://github.com/Akai-Sin/MusicKioku/actions/runs/51306435494) | [`8aff6d9d9d63b33038083644eb1830e475c09b14`](https://github.com/Akai-Sin/MusicKioku/commit/8aff6d9d9d63b33038083644eb1830e475c09b14) | The build included the updated READMEs and screenshots. Windows passed 948 application tests and 4 installer tests. The publisher updated the [MusicKioku tag and downloads](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku). |

The [Windows build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51306435494/artifacts/17652997457) matched SHA-256 `bc5d8fb3c172b5c81bf9eaa5c21bf6f4207a1935e5b835e208f6d7c8d3653f69`. The build used extension commit `c349ad06f6fbdfb402e5714dcc324d4505924387`.

- The application and installer each contain all seven approved icon sizes.
- All 13 installer payload files match their portable counterparts. All eight bundled extension files match Release #18.
- The source ZIP contains both READMEs and all six previews. It captures the release commit, so later verification notes appear only on `main`.
- All four public SHA-256 digests match the build. The table below applies to Release #19.

**Windows UI testing** — On 23 December 2026, the owner confirmed completion of the full Windows interface review for this update. This manual confirmation is separate from CI and package verification. See the [Windows checklist](../operations/TESTING.md#manual-windows-checks).

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Portable.zip | `4f9e802f0ab0a88f7b975fec391350ffe001d487fe7bd7ed265eb8e83be7cf01` |
| MusicKioku-Setup.exe | `b5c570534b1432fcea5fff0e6f025474daf33e4524438ea60c44a23bc7333515` |
| MusicKioku-Source.zip | `ee73ca272ad4a03ccc66a40325bc6b48ab09db4097f96550c81b3192d98faf3d` |
| SHA256SUMS.txt | `5537bff8a83478d6483b96997a03e04cb10f031a634fb768fb83209e8c9ddb7f` |

## 2026-12-23 · Documentation policy

The owner requested the [documentation rule](../agent/RULES.md#documentation-after-merge) on main. [CI #90](https://github.com/Akai-Sin/MusicKioku/actions/runs/51249505875) passed at `91ca263161d68ef8e42f3869ce18f45ef06c826a`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All ten offline publisher tests passed. The preview installer was skipped on main. This documentation change leaves Release #18 unchanged.

## 2026-12-23 · Pixel Midnight Memory published

[Release #18](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099) updated the [stable Windows x64 release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) at `4e90e0220426b9aefa3ce892c1e49b3a4e84fa05` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 948 application tests and four installer tests with zero failures and 48 ignored application tests. The publisher verified the tag and all four asset digests.

The [downloaded archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099/artifacts/17624607689) matched SHA-256 `3a548e55d7e307aa1e88a76452467d5f72d4c9ea4d1ac3e6f854d2909d86e025`. Both executables contain all seven approved icon sizes. The 13 installer files match the portable package and all eight extension files match Release #17. The source ZIP identifies the release commit and includes the verified logo assets and both READMEs. Native Windows visual inspection remains unverified.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `e2b6349078ed74f5c57a348f168cffcb607173455bfe0fe16e38f18958b40528` |
| MusicKioku-Portable.zip | `618a7ca0bffe9457b965bc9dd219a503a11ef289b5bb525c2eadc35f8bc9cf18` |
| MusicKioku-Source.zip | `c2924ee9f3e3368d0a456e3d964b61945c1ba8e376b99cd50bc550adce7b90ab` |
| SHA256SUMS.txt | `11c10f7f908600e74813aef367bcb3448f40c8257d613b0d6687d280bcc7b800` |

## 2026-12-23 · Pixel Midnight Memory merged

The owner approved merging [PR #20](https://github.com/Akai-Sin/MusicKioku/pull/20) and updating the stable release. [CI #89](https://github.com/Akai-Sin/MusicKioku/actions/runs/51238554804) passed on main at `4cecba9b3daacfac34870304dd5b70ac04ce19fb`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All ten offline publisher tests passed. Preview packaging was skipped on main. The next step at this checkpoint was the authorized Windows x64 release.

## 2026-12-23 · Pixel Midnight Memory Windows preview

[PR #20](https://github.com/Akai-Sin/MusicKioku/pull/20) updates the sidebar, default application and installer icons, both README logos, site artwork and Discord badge. Explicit alternative icons and service selectors remain available.

[CI #88](https://github.com/Akai-Sin/MusicKioku/actions/runs/51217889286) passed on `a4d845c9b7282dd79551a19b40c93236d1e87c9c` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All four installer tests and ten offline publisher tests passed.

The [preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51217889286/artifacts/17617411749) matched the GitHub digest. Both x64 PE resource tables contain all seven expected icon sizes. The app embeds the new sidebar image and default badge. All 13 payload files matched the portable build and all eight extension files matched Release #17.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `4c52fffe8369b8e69a7959aae655f03edd2c2f5bcf8bff7c14b694fc3be8bfd9` |
| MusicKioku-Setup.exe | `583ec2c0b150b6c8f42d625110f941e2278eca9d5486ca806f2461c3b7c1b419` |
| MusicKioku-Portable.zip | `4adc992214dfdf20254c63af078bbe19f46248ec8211d358076445b1a52a654f` |

At preview time, Release #17 was current and the public Discord badge still referenced the previous image on main. The owner reviewed simulated layouts. Native Windows visual inspection was not independently verified.

## 2026-12-23 · Release #17 · Sidebar branding for Windows x64

[Release #17](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482) updated the [stable MusicKioku release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) from `f2f18732629b3ee24186e43803294d10c9c41373` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The owner accepted the preview before publication. Windows passed 947 application tests and four installer tests. There were zero failures and 48 ignored application tests.

The downloaded [build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482/artifacts/17605369738) matched SHA-256 `d9eda7b383c76cd528276ff57dbc3b4cc0e6b73bd18fa49ee8a647010064b0cb`. The stable tag and source ZIP identify the same commit. Both executables are x64 and retain all seven original icon frames. The sidebar image matches the preview, all 13 installer payload files match the portable build and the eight extension files match Release #16.

The public download links and asset digests matched the build. The description retained the feature, download, installation and license sections. Publication is complete.

| Public file | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `bcdf2d2128da6462aaefa147c7a5aaa1939fd8a482539bc9994073ddeaccce99` |
| MusicKioku-Portable.zip | `611a0f385a372c9e1ae0c23570822317f5beac7e8113e3557c1550bd74f0e8f5` |
| MusicKioku-Source.zip | `8e2a713949742e53c945ec774abd10e3ac8a122cf268cf674e82d6218762f73c` |
| SHA256SUMS.txt | `897f30b182fcc1c67b7581092b4bad599738e4b47c274a6700498f351df99b10` |

## 2026-12-23 · Sidebar branding merged

The owner accepted the Windows preview from [CI #86](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880) and approved both merging [PR #19](https://github.com/Akai-Sin/MusicKioku/pull/19) and updating the stable release. The only changes after the preview build were progress and task records.

[CI #87](https://github.com/Akai-Sin/MusicKioku/actions/runs/51197413502) passed on main at `d318098e3a57b96764bc92d20b87ad4e1f929b1f`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. Preview packaging was skipped on main. The next step at this checkpoint was the approved Windows x64 publication.

## 2026-12-23 · Sidebar Windows x64 preview

[Draft PR #19](https://github.com/Akai-Sin/MusicKioku/pull/19) enabled the existing preview job for the sidebar branch. [CI #86](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880) passed on `944b111ef5bdfae4c52e82479ba09f5ed3141437` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. The 10 offline publication tests and four installer tests passed.

The downloaded [preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880/artifacts/17604422363) matched the GitHub digest. Both executables are x64 and all 13 embedded installer files matched the portable build. The application contains the sidebar PNG. Both executables retain all seven original icon frames. The eight extension files matched Release #16.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `2c9f7c2a00e3ef6c123afd6a41a3299b4af76f34ee94f13a17921597e32f37c9` |
| MusicKioku-Setup.exe | `111d5fc62654846e2dcee5d97d0f8d9960e05aa9e9ed68aafa50948ce53b2c91` |
| MusicKioku-Portable.zip | `afe45168418477fdc68174a663e0f729a5429ff3b887edca08c13cdb48f9d811` |

At this checkpoint the preview awaited review of both service selections, the home action and a narrow sidebar. The owner later approved the merge and Release #17.

## 2026-12-23 · Sidebar branding

The `ui/musickioku-sidebar-brand` branch uses a transparent sleeping cat and the MusicKioku name in the expanded sidebar for both services. The existing service switcher, home destinations and desktop icon are unchanged.

[CI #85](https://github.com/Akai-Sin/MusicKioku/actions/runs/51182603196) passed on `c116056bf8a76c3502f55fc69407b6e61be26689` by manual dispatch. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. The Windows preview installer job was skipped.

A local font metrics check covered 2,727 combinations of width, margins and font. The layout preview is a simulation. At this checkpoint, visual review and merge approval were pending. This revision was not published.

## 2026-12-23 · Extension documentation and release descriptions

[PR #18](https://github.com/Akai-Sin/MusicKioku/pull/18) clarified Songlink and Deezer requests, the local catalog cache and user-initiated WebView2 sign-in. The publisher now omits change notes on first publication, updates and retries. Rendering the current public description offline preserved its text after line-ending normalization.

[CI #83](https://github.com/Akai-Sin/MusicKioku/actions/runs/51137176483) passed at `8dc14bd2ebe25149f2ff74eac18e55a331f14620`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. Preview packaging was skipped. The owner approved merging after CI passed and keeping Release #16 unchanged.

[Post-merge CI #84](https://github.com/Akai-Sin/MusicKioku/actions/runs/51140624331) passed on main at `fa0033bc66ec3924a6558b747f0e0436933bfcdf` with the same platform and publisher test counts, zero failures and no preview build. The stable tag, public description and all four asset digests matched Release #16. No publication or further action is needed.

## 2026-12-23 · Release #16 · Extension Resolution for Windows x64

[Release #16](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283) published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) from `b5e281728b722b6c7f6b124c90644bdcb8dfaa38` with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 947 application tests and four installer tests with no failures and 48 ignored application tests. The stable tag and all four asset digests matched the build. The published description retains the established feature, download, installation and license sections. No real-world latency measurements were reported.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-Portable.zip` | `cc7eaa60bd34ce2001ddf51df29018ebca4efd07fccf844361b528d6eda29821` |
| `MusicKioku-Setup.exe` | `7e8a7bda3d987ebf27f1f872cdd156d8ef8128a861ab8955c595c1f1362ebd65` |
| `MusicKioku-Source.zip` | `67d4763b7e4d1ecd188058c7a292bfa15cbfd5e9058c36a6ed734da7ef672ea0` |
| `SHA256SUMS.txt` | `8d0b81906905b7b5852f6570c6a68feffa7b6c850e1c45dca556f57322843d4d` |

The [build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283/artifacts/17578857533) has SHA-256 `78817b94c1fba79c86bd2b8dfa9bf7cdc575fdc4d26cc6c87cd8804ac937ab5c`. Publication is complete.

## 2026-12-23 · Extension Resolution merged

[CI #82](https://github.com/Akai-Sin/MusicKioku/actions/runs/51130364716) passed on the documentation update at `d7ae6da64ae50c3e8b588945d1a1c5acbedd8b9f`. Windows passed 947 tests, Ubuntu 946 and macOS 940. All platforms had zero failures and 48 ignored tests each. Ubuntu passed eight offline publication tests. Preview packaging was skipped on main. The approved release was ready to build.

The owner approved [PR #17](https://github.com/Akai-Sin/MusicKioku/pull/17) and requested publication. [Post-merge CI #81](https://github.com/Akai-Sin/MusicKioku/actions/runs/51129194057) passed at `91e0f2a444f3eca8ff384a84e9de29b3f7e065be`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform ignored 48 with zero failures. All eight offline publication tests passed. The preview installer was skipped on main as expected. Next step at this checkpoint was the approved Windows x64 release. No real-provider measurements were supplied.

[CI #80](https://github.com/Akai-Sin/MusicKioku/actions/runs/50983375555) tested `b5464b25713dd5615026b8fa11a6045c8ee4bed6` with the same application test counts, eight offline publication tests and four installer tests. All 13 embedded files matched the portable build. The [preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50983375555/artifacts/17517315005) installer delivered for owner testing had SHA-256 `bfbae6e56b4e993ce2c0eb3c47f33886390629790906a368e39987c236aa2710`. This digest applies only to that preview.

## 2026-12-22 · Extension Resolution preview

[CI #79](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344) at `5fa6bbe01fb3a2bb21ab6bc2b6218823fceb6db5` passed with 947 Windows, 946 Ubuntu and 940 macOS tests. Each platform ignored 48 tests and had zero failures. Eight offline publication tests and four installer tests passed. The regression suite covered identical concurrent lookups, cancellation, source exclusions, source pinning and HTTP 200 probes that do not wait for EOF.

The [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344/artifacts/17514288500) bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Artifact ZIP SHA-256 `89df47a66e23eeaf12699547491ac4a4b44d3e961df9fca3b023c1248e99af22`. The workflow checked the installer PE header. [PR #17 checks](https://github.com/Akai-Sin/MusicKioku/pull/17/checks) track the subsequent packaging verification for the same application source. At this checkpoint, manual playback, latency comparison and owner approval were pending.

MusicKioku Desktop is officially released and in active development. The owner authorized a separate preview branch, `perf/extension-resolution-preview`, from `744cd2cba165231d1c986e42105e5874bf13e60e`. This supersedes the earlier deferral. This preview left the public build unchanged. See [preview checks](../operations/TESTING.md) and [tasks](TASKS.md).

## 2026-12-22 · Documentation relocation

Moved the public [security policy](../SECURITY.md) and [contributor guide](../CONTRIBUTING.md) to docs, [attribution](../legal/NOTICE.md) and [privacy](../legal/PRIVACY.md) to docs/legal, and [release history](CHANGELOG.md) and [translation instructions](TRANSLATING.md) to docs/development. The [agent guide](../../AGENTS.md), [README](../../README.md) and [license](../../LICENSE) remain at the repository root.

[CI #78](https://github.com/Akai-Sin/MusicKioku/actions/runs/50973110227) passed on main at `3418baeda18fb48c18df616b43428860cddf1b8a`. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each platform ignored 48 tests with zero failures. Ubuntu passed all eight offline publication tests, including the attribution link for new and reused notes. The branch-only Windows preview was skipped as expected. Local checks covered 270 internal links before this entry and verified the relocated files in a documentation archive.

The owner approved correcting the attribution link in the [published release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku). The release body changed only at that URL. The tag, target and four uploaded asset IDs and digests were unchanged. No new build was published. No corrective work remains for this move.

## 2026-12-22 · Documentation transition

The [agent guide](../../AGENTS.md) now routes work by topic. This file tracks new results. [STATUS.md](../STATUS.md) preserves earlier CI logs, preview checks, publication records and historical hashes through Release #15. The documentation transition changes no application behavior.

### [CI #77](https://github.com/Akai-Sin/MusicKioku/actions/runs/50970968680) · Passed

Tested `8806c5103e8317594cef220a14d47aaabbe25daa` on main. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each platform had zero failures and 48 ignored tests. Ubuntu also passed all seven offline publication tests. The Windows preview job was skipped as expected on main. No installer or manual playback test was produced by this run.

All 25 Markdown documents in the guide were accounted for. Local checks resolved 226 internal Markdown links across 28 changed files. No CI failure requires follow-up. Extension Resolution was still deferred at this checkpoint.

## Previous application and publication baseline

| Check | Revision | Result |
| --- | --- | --- |
| [CI #75](https://github.com/Akai-Sin/MusicKioku/actions/runs/50396567119) | `1e72ee0d01c8a1c7c6fa36212e62e29c9995c890` | Windows 943, Ubuntu 942 and macOS 936 passed. Each ignored 48. Seven offline publication checks passed. Preview skipped on main. |
| [Release #15](https://github.com/Akai-Sin/MusicKioku/actions/runs/50397922526) | `8d70438341593e5fdfdd95178ee1b30e985cf5a7` | Windows build and publication succeeded on 19 December 2026 (Vietnam). Four public assets verified. The owner manually tested the preview. |

These results apply to the listed revisions. [Tasks](TASKS.md) tracks remaining work. See [limitations](KNOWN_ISSUES.md) before interpreting a skipped job or audit result.

## Recording the next result

Only after owner approval and merge into `main`, record each relevant run’s link, tested SHA, platform outcomes, failures or skips, limitations and next step. Exclude rejected and skipped changes. Link manual observations to the exact preview tested. Update [tasks](TASKS.md) and follow the [workflow](../agent/WORKFLOW.md).
