# Desktop verification

Run `cargo test --locked` from the [prepared checkout](ENVIRONMENT.md). Follow [contributor checks](../CONTRIBUTING.md) for Clippy. Verify that each filter selects tests and report ignored cases separately.

| Command | Expected coverage |
| --- | --- |
| `cargo test --locked stream::tests` | [Full Buffer](../architecture/AUDIO_ENGINE.md#transfer-policy) startup, reserve, worker count, paused fill, retained seeks and sequential limits |
| `cargo test --locked search_selection` | Neutral and missing covers, hue and text contrast in both themes |
| `cargo test --locked hires_` | Eligibility, paused fill, coordinates, coalescing, concurrency and fallback |
| `cargo test --locked http_200_` | Short tails, pause and seek, speculative retention, truncation, cancellation |
| `cargo test --locked all_extension_notices_are_log_only` | Extension notices remain in logs |
| `cargo test --locked gtk_variant_string_iteration` | Linux GTK3 iterator backport |
| `cargo test --locked i18n` | Localization consistency |
| `cargo test --locked --manifest-path xtask/Cargo.toml` | Documentation regressions, owner identity, release state, tag movement, package integrity and safe retries |

## Release verification

From the repository root, use the following commands without GitHub credentials. Pass the extracted Actions artifact directory, not the public downloads alone.

- `cargo xtask verify-preview DIR PAYLOAD` compares the preview with the matching staged `installer_win/payload.zip` from the same build. Keep this ZIP until verification completes.
- `cargo xtask verify-release DIR SHA` checks the ten consolidated release artifact files, including `BUILD.txt`, against the full application commit SHA. It checks the installer architecture, archive integrity, source revision and digests without uploading assets or moving the tag.

On each native runner [verify-native.sh](../../scripts/verify-native.sh) compares packaged extension files and the seed against fresh staging. Linux compares the extracted deb and tar executables and checks linked libraries. Both Mac runners verify the same DMG checksum, mount it read-only and copy the app. Check the Applications shortcut, plist, both executable architectures, signatures and library paths. Each runner launches one packaged executable with a fresh muted profile and requires a rendered PNG. Separately test clean installation, sign-in, playback, output switching, seek, pause, next-track buffering and restart on physical systems. A rendered frame does not verify these behaviors.

Run the [offline publisher tests](../../xtask/src/publish/tests.rs) without GitHub credentials. Missing or draft releases and missing or incorrect authors must cause zero writes. An incorrect digest must prevent moving the tag. Retrying a verified release must skip unchanged uploads.

For an authorized publication, check the [release author](RELEASE.md#release-author), stable tag, commit, public filenames and digests on GitHub. A successful build-only run supplies an artifact but leaves the public release untouched.

## Icon regression checks

Run `cargo test --locked appicon::tests` for icon decoding, transparent corners and asset consistency. Run `cargo test --locked badge_can_be_the_picked_app_icon` for the Discord selection. The asset test compares the 256 px README image, 128 px default badge and 32 px favicon with the matching default icon frames. It checks only the dimensions of the sidebar PNG. Run `cargo test --locked sidebar_mascot_paint_shifts_up_without_resizing_or_moving_horizontally` for the three-point paint offset while preserving dimensions and horizontal position.

## README capture verification

[PR #31](https://github.com/Akai-Sin/MusicKioku/pull/31) established the layout. [PR #32](https://github.com/Akai-Sin/MusicKioku/pull/32) replaced the images. Compare the [English gallery](../../README.md#showcase) and [Vietnamese gallery](../readme/README_vi.md#ảnh-chụp-màn-hình) with the [capture record](../architecture/UI_UX.md#readme-screenshots). Confirm that Kioku-chan appears above the J-Pop playlist. Check all six full-size Showcase links, including JANE DOE under Lyrics beside the Extension Store, against the original PNGs. The mascot is separate from the seven screenshots. Inspect each full-size capture for stray mouse pointers, especially over controls and text. The owner’s Song Info image confirms both buffers reached 100% in one session. Assess pause, seek and provider latency separately.

For the [site preview](../../site/index.html), open the page from a full checkout or serve the repository root and visit `/site/`. Copying only `site/` omits the sibling `docs/screenshots/` directory. The seven visible screenshots and playlist preload use relative paths. Structured metadata uses public URLs for the same files. Other page resources such as web fonts may still need a network connection.

[PR #38](https://github.com/Akai-Sin/MusicKioku/pull/38) superseded the 48 archived references from [PR #36](https://github.com/Akai-Sin/MusicKioku/pull/36). All seven PNGs decoded offline and matched their Git blobs. HTML and JSON-LD parsed successfully. A simulated DOM exercised four timed transitions and four tab selections. Verify cropping, wrapping and tab selection in a real desktop and mobile browser separately. The old sidebar and store images remain linked only as [historical evidence](../STATUS.md).

## Manual Windows checks

The owner confirmed full Windows UI testing for [Release #19](../development/PROGRESS.md#release-19) on 23 December 2026 and successful real Windows testing of the [sidebar alignment preview](../development/PROGRESS.md#2026-12-24--sidebar-mascot-optical-alignment) on 24 December 2026. These owner confirmations are independent of CI and Linux screenshots. The owner approved the PR #23 preview captures, merge and release; this is not a separately reported manual Windows runtime test of PR #23. The checklist below also covers playback, upgrades and extension behavior. Track those results separately from the visual review.

1. Record the app SHA, extension SHA and installer digest. Use a fresh profile to check default volume before playing audio. Start at a safe listening level.
2. Back up an existing profile, upgrade and verify folder casing, saved volume and library data. Check portable mode separately.
3. Test a lossy track and FLAC below the retention limit. Pause before completion, check current and next progress, seek within retained data, resume and skip. Check oversized ranges and sequential rejection separately. Change the queue while preload is active. Check the next song and output mode.
4. Trigger extension verification in settings and playback. Check logs, requested sign-in and native messages against [behavior](../product/BEHAVIOR.md).
5. On a fresh profile, compare the installer, executable, shortcut, taskbar and tray against the [default icon](../../assets/icon/icon.png). Select another icon and restart. Check the window and tray retain the choice while the EXE files keep their embedded icons.
6. Switch services with the sidebar expanded at normal and minimum widths. Check the name fits beside the optically centered mascot, the service logos stay distinct and clicking the header opens the active home page. Collapse and reopen the sidebar.

Keep preview observations in the PR or conversation. After owner approval and merge into `main`, record the exact artifact, platform, steps, observed result and untested cases in [progress](../development/PROGRESS.md). Automated checks alone cannot verify audible output.

## Default extensions

Run `cargo test --locked builtin_` and `cargo test --locked retained_sources_preserve_clean_order_auto_pins_and_manual_installs`. Use a fresh installer profile and separate empty Portable directory. Check both sources enabled, FLAC first, then Aura. Reverse their order and restart to confirm persistence. Check the offline Store, simulated online refresh, cached count and reinstall. Extra IDs from the default feed must stay out while manual and custom installs remain available. Check Sequential and Hedged fallback, pins and disabling either or both sources.

## Extension Resolution regression checks

Run `cargo test --locked catalog_lookups`, `cargo test --locked audio_candidate_filter`, `cargo test --locked audio_probe_stops` and `cargo test --locked test_track_and_pin` alongside the full suite. Compare a cold start and repeated plays with the same extensions and quality settings. Check Auto, a pinned source, disabled providers, rapid skips, fallback and a strict FLAC download. Record misses and time to audible output separately from the provider trace.

## Profile recovery drill

Proposed manual verification, not a recorded pass. Use synthetic data and the [backup procedure](ENVIRONMENT.md#profile-location-and-backup). Record OS, build SHAs, installation mode and observed results without private values.

1. Start the original verified binary against an isolated copy using a process-scoped `YTM_DATA_DIR`. Confirm the path, saved volume, queue, library and extension settings after restart. Stop on unexpected writes outside the copy.
2. Test upgrade on a second copy. Inspect schema readers, defaults and migrations for both revisions. Check restart, missing fields and sign-in requirements. Keep fresh-install and existing-profile results separate.
3. For rollback pair the prior verified binary with another copy of its pre-upgrade backup. Never open the only migrated profile with older software. Stop on data loss, schema errors or missing settings. Keep both snapshots intact and report the mismatch.
4. Exit the isolated process. Confirm the original is unchanged. Repeat separately for installed and portable modes before claiming support.

## Architecture review example

For [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27), trace `TrackDecoder::prime`, `needs_bandwidth` and `FULL_BUFFER_MAX` in [stream.rs](../../src/stream.rs) through [backend scheduling](../../src/backend.rs). Check the exact limit and the first byte over it. Test a seek that leaves a gap, a short track and a paused current track plus one preload. Confirm both READMEs distinguish independent work from sequential HTTP. Keep the original Hi-Res measurements scoped to their tested conditions. Device buffer presets stay unchanged because they govern output, not network retention. Record untested live cases in [tasks](../development/TASKS.md).

## Documentation checks

Run `cargo xtask check-docs` at the repository root. The [checker](../../xtask/src/docs.rs) reads both root guides and Markdown under `docs/` and `.agents/skills/`. It checks headings, fences, local links, image paths, the 4/7/8/6 routing inventory and required progress fields. Run `cargo test --locked --manifest-path xtask/Cargo.toml` for label capitalization, CPU mapping, republishing and negative cases. Compare the actual GitHub release separately because offline checks validate the template. Normalize line endings and compare [Downloads](RELEASE.md#downloads) verbatim. Check the generated introduction, platform icons and manual update reminder. Confirm that a second pass preserves customized Features and License text without duplicating icons. Check the [PR handoff](../agent/WORKFLOW.md#pr-handoff) separately.

The [consistency checks](../../xtask/src/docs/consistency.rs) compare selected current claims. Use the following evidence when resolving a diagnostic.

| Area | Compare |
| --- | --- |
| [Desktop distribution](../../xtask/src/docs/consistency/distribution.rs) | Match the release guide to generated Downloads, the verified asset list to both installation guides and the download count to requirements. Compare the native runner matrix with the environment table and the locked installer fetch in BUILD with both workflows. |
| [Transfer policy](../architecture/AUDIO_ENGINE.md#transfer-policy) | Per-track and combined limits, both README languages, format scope, pause, preload and oversize behavior. Check block sizes, workers, reserve, retention and batching against [stream constants](../../src/stream.rs). |
| [Bundled extensions](../architecture/EXTENSIONS.md#bundled-pair) | Default order and enablement across product guidance and both READMEs. Compare [build versions](BUILD.md) with the [pinned pair](../../scripts/default-extensions.json). |
| [Search selection](../architecture/UI_UX.md#search-selection) | Top search field, cover color and missing-art fallback against [expected behavior](../product/BEHAVIOR.md). |
| [Skill index](../agent/SKILLS.md) | Folder and front matter names, one-line descriptions, index entries and five nonempty sections. |

### Resolving a discrepancy

1. Compare the reported paths with the approved change and its tests. The checker recognizes specific wording and numeric expressions. Review equivalent rewordings and untested claims manually. Keep historical measurements tied to their original revisions.
2. Follow the [architecture review](../agent/WORKFLOW.md#architecture-consistency-review). Use the suggested review areas from the recorded SHA to HEAD. Inspect the actual diff too, including uncommitted edits. If the diff is unavailable, review the full matrix. Record why related guidance changed or stayed valid.
3. Resolve document conflicts before handoff. For [pending source warnings](CI_CD.md#documentation-warnings), keep proposed behavior in the PR. After an approved merge, reconcile the affected documents and record the reviewed main SHA in [progress](../development/PROGRESS.md). For changes to the checker, run the [regressions](../../xtask/src/docs/consistency/tests.rs) with `cargo test --locked --manifest-path xtask/Cargo.toml`.
4. Run `git diff --check` and `cargo xtask check-docs`. For handoff, fetch main and run `cargo xtask check-docs --main origin/main` with the reviewed files checked out. This also rejects source discrepancies, missing or diverged history and changes since the checkpoint outside `AGENTS.md`, `README.md` and Markdown under `docs/` or `.agents/skills/`. Investigate the diff before advancing the checkpoint. Verify live approvals, CI, tag and release author on GitHub.

Report automated tests, Linux UI captures, real Windows observations, preview packages and official downloads separately. Bind each result to its SHA and artifact where applicable.
