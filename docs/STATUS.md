# MusicKioku development status

## Desktop maintenance

- Baseline [CI #55](https://github.com/Akai-Sin/MusicKioku/actions/runs/49146138375) passed on `main` at `4ca7c805bd1369c497bf7a1e677f03ec3b251856`. Windows passed 936 tests, Linux 934 and macOS 929. Each skipped 48 ignored tests. The Hi-Res preview job was skipped by design.
- Next, validate the GTK3 dependency update on a dedicated branch. Keep the completed audio work unchanged and wait for owner approval before merging.

## Hi-Res buffering and download optimization — complete

- Merged PR: [#8](https://github.com/Akai-Sin/MusicKioku/pull/8), merge commit `3f0c0550ff9301d24f9e77db8be31f58cd03eff7`.
- Post-merge [CI #54](https://github.com/Akai-Sin/MusicKioku/actions/runs/49144989440): Windows, macOS and Linux build/test passed; branch-only preview packaging skipped as intended.
- Preview [CI #53](https://github.com/Akai-Sin/MusicKioku/actions/runs/49140233286): all platform tests and Windows installer packaging passed. Owner confirmed the real-world benchmark was satisfactory; exact throughput measurements were not supplied.
- Eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB buffers fully while paused. Six range workers, up to 1 MiB coalesced HTTP ranges, byte-range checks and single-block fallback. One-track prefetch and playback quality settings unchanged.
- Official GitHub release assets have not been republished as part of this update.

## Remaining work

- Track dependency maintenance separately from the completed audio optimization. Follow SECURITY.md for reporting and handling security issues; do not dismiss unresolved advisories just to obtain a green status.
- Publish a verified Windows installer only after the maintainer requests a release update.

## CI synchronization

Keep this file current after completed CI runs, recording pass/fail, limitations and next steps. Documentation-only status updates are excluded from the existing push CI trigger.
