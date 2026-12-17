# MusicKioku — AI agent instructions

## Scope and source of truth
- Work on the Rust desktop application in Akai-Sin/MusicKioku, not the Android app or extension repository. Read docs/STATUS.md, SECURITY.md, NOTICE.md, Cargo.toml, Cargo.lock and relevant workflows before changes.
- Fetch latest main and inspect Git status, open PRs and GitHub Actions. Treat checked-in code and verified CI logs as authoritative; never invent results.
- Keep the existing UI, playback, extension behavior and user data compatible unless explicitly instructed otherwise. Do not revive abandoned work.

## Git, CI and delivery
- Main is the stable released-project baseline. Use a dedicated branch from latest main for functional/security changes. No merge without explicit owner approval, and no official release publication without a separate owner request.
- Before committing/pushing or dispatching a workflow, verify the prior relevant CI has completed. Do not start overlapping CI, cancel running CI, or push speculative fixes while CI runs. If CI failed, investigate the actual logs and fix that failure first. One coherent change per commit.
- Run relevant local tests before pushing; use cargo test --locked and targeted regression tests. Validate Windows, Linux and macOS in CI. Keep workflows consolidated; reuse existing CI rather than adding redundant workflows.
- After each completed CI (pass or fail), update docs/STATUS.md with run link, tested SHA, verified outcomes, outstanding issues and next step. Keep this file and AGENTS.md synchronized with project rules. Push CI on main ignores changes limited to README.md and docs/**. Pull requests evaluate the full diff, so a status-only commit on a code PR can trigger CI again. Other root documents are included in push CI.
- For substantial changes, provide a verified Windows x64 test installer before requesting merge approval. Use scripts/package-win.ps1 and the existing build pipeline; validate executable and SHA-256, record app and bundled extension revisions. Keep delivery and release names version-free (MusicKioku-Setup.exe, MusicKioku-Portable.zip, MusicKioku-Source.zip). Do not publish a test build as a release.
- Do not create schedules or recurring checks unless expressly requested. Report actual work, blockers, and what remains unverified.

## Audio invariants
- Preserve bit-perfect mode, FLAC quality, Balanced/Deep Buffer playback settings and audio output behavior. Do not confuse file transfer buffering with decoder/device buffers.
- Keep audio prefetch limited to one upcoming track with existing 256 MiB speculative retention budget.
- Preserve verified Hi-Res behavior in src/stream.rs: eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB fills while paused; six range workers, small startup/seek blocks, up to 1 MiB coalesced ranges, exact Content-Range and length checks, single-block fallback. Preserve cancellation, memory bounds and seek behavior. Sequential HTTP 200 and oversized/unknown streams do not have identical acceleration guarantees.

## Dependency security maintenance
- PR #9 is merged; post-merge CI #60 passed. The GLib backport and Cargo dependency updates are the current baseline. See docs/STATUS.md and NOTICE.md for evidence and remaining limitations.
- Automated dependency-update service is disabled by owner decision. Do not re-enable it, add its configuration or schedule automatic dependency updates without explicit authorization.
- Use manual Cargo Audit during authorized maintenance, record audit database revision, results and unmaintained-package warnings. Verify vendored source against upstream independently; registry-only audit results are not sufficient to validate a path dependency.
- Preserve the GLib 0.18.5 backport and GTK3 compatibility until a compatible fixed upstream release is verified. Use cargo tree --locked to examine target-specific dependencies. Do not force incompatible lockfile updates or dismiss unresolved security risks.
- Follow SECURITY.md and NOTICE.md; keep private credentials/runtime data out of Git and preserve licenses and attribution.

## Development priorities
- Hi-Res optimization and current security maintenance are complete. Preserve the existing 6-worker, 1 MiB HTTP range configuration; no adaptive range or increased concurrency changes are authorized.
- Extension Resolution is the owner-selected future development area, but is explicitly deferred. Do not implement, profile, create a branch for, or otherwise begin that work until requested.
- Do not publish official release assets without a separate owner request. Keep stable main unchanged except for authorized maintenance and documentation synchronization.
