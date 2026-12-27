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
| `cargo test --locked --manifest-path xtask/Cargo.toml` | Offline checks for owner identity, release state, tag movement, package integrity and safe retries |

## Release verification

From the repository root, use the following commands without GitHub credentials. Pass the extracted Actions artifact directory, not the public downloads alone.

- `cargo xtask verify-preview DIR PAYLOAD` compares the preview with the matching staged `installer_win/payload.zip` from the same build. Keep this ZIP until verification completes.
- `cargo xtask verify-release DIR SHA` checks the five release artifact files, including `BUILD.txt`, against the full application commit SHA. It checks the installer architecture, archive integrity, source revision and digests without uploading assets or moving the tag.

Run the [offline publisher tests](../../xtask/src/publish/tests.rs) without GitHub credentials. Missing or draft releases and missing or incorrect authors must cause zero writes. An incorrect digest must prevent moving the tag. Retrying a verified release must skip unchanged uploads.

For an authorized publication, check the [release author](RELEASE.md#release-author), stable tag, commit, public filenames and digests on GitHub. A successful build-only run supplies an artifact but leaves the public release untouched.

## Icon regression checks

Run `cargo test --locked appicon::tests` for icon decoding, transparent corners and asset consistency. Run `cargo test --locked badge_can_be_the_picked_app_icon` for the Discord selection. The asset test compares the 256 px README image, 128 px default badge and 32 px favicon with the matching default icon frames. It checks only the dimensions of the sidebar PNG. Run `cargo test --locked sidebar_mascot_paint_shifts_up_without_resizing_or_moving_horizontally` for the three-point paint offset while preserving dimensions and horizontal position.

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

Run `cargo xtask check-docs` at the repository root. The [checker](../../xtask/src/docs.rs) returns a nonzero status on errors. CI runs this offline check on every change. It covers the root guides and Markdown under `docs/`, including local inline links and HTML image paths.

For handoff, fetch main in a full checkout and run `cargo xtask check-docs --main origin/main`. The extra check flags diverged history or changes outside Markdown under `docs/` and the root README since the recorded SHA. Review the comparison and refresh the checkpoint after approved changes land. This extra step runs locally because a new merge precedes its documentation update.

Check Markdown structure, code fences, relative links, images, target paths and heading fragments. Confirm the 4/7/8/6 routing inventory, required state fields and [PR handoff](../agent/WORKFLOW.md#pr-handoff). Run `git diff --check` and compare the recorded main SHA with the fetched main ref. Inspect any newer diff, Actions, tag and release author directly. Offline validation cannot establish live approval or CI status.

Report automated tests, Linux UI captures, real Windows observations, preview packages and official downloads separately. Bind each result to its SHA and artifact where applicable.
