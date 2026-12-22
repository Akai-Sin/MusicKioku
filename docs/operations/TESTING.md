# Desktop verification

Run `cargo test --locked` from the [prepared checkout](ENVIRONMENT.md). Follow [contributor checks](../CONTRIBUTING.md) for Clippy. Verify that each filter selects tests and report ignored cases separately.

| Command | Expected coverage |
| --- | --- |
| `cargo test --locked hires_` | Eligibility, paused fill, coordinates, coalescing, concurrency and fallback |
| `cargo test --locked http_200_` | Short tails, pause and seek, speculative retention, truncation, cancellation |
| `cargo test --locked all_extension_notices_are_log_only` | Extension notices remain in logs |
| `cargo test --locked gtk_variant_string_iteration` | Linux GTK3 iterator backport |
| `cargo test --locked i18n` | Localization consistency |
| `python3 -m unittest discover -s scripts -p test_publish_release.py` | Offline publication tests with simulated releases |

## Manual Windows checks

1. Record the app SHA, extension SHA and installer digest. Use a fresh profile to check default volume before playing audio. Start at a safe listening level.
2. Back up an existing profile, upgrade and verify folder casing, saved volume and library data. Check portable mode separately.
3. Play an eligible FLAC, pause, seek, resume and skip. Change the queue while preload is active. Check the next song and output mode.
4. Trigger extension verification in settings and playback. Check logs, requested sign-in and native messages against [behavior](../product/BEHAVIOR.md).

Record the exact artifact, platform, steps, observed result and untested cases in [progress](../development/PROGRESS.md). Automated checks alone cannot verify audible output.

## Extension Resolution regression checks

Run `cargo test --locked catalog_lookups`, `cargo test --locked audio_candidate_filter`, `cargo test --locked audio_probe_stops` and `cargo test --locked test_track_and_pin` alongside the full suite. Compare a cold start and repeated plays with the same extensions and quality settings. Check Auto, a pinned source, disabled providers, rapid skips, fallback and a strict FLAC download. Record misses and time to audible output separately from the provider trace.
