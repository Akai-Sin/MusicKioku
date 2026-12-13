# MusicKioku — AI agent instructions

## Scope and source of truth
- Work on the Rust desktop application in Akai-Sin/MusicKioku, not the Android app or extension repository. Read docs/STATUS.md, SECURITY.md, NOTICE.md, Cargo.toml, Cargo.lock and relevant workflows before changes.
- Fetch latest main and inspect Git status, open PRs and GitHub Actions. Treat checked-in code and verified CI logs as authoritative; never invent results.
- Keep the existing UI, playback, extension behavior and user data compatible unless explicitly instructed otherwise. Do not revive abandoned work.

## Git, CI and delivery
- Main is the stable released-project baseline. Use a dedicated branch from latest main for functional/security changes. No merge without explicit owner approval, and no official release publication without a separate owner request.
- Before committing/pushing or dispatching a workflow, verify the prior relevant CI has completed. Do not start overlapping CI, cancel running CI, or push speculative fixes while CI runs. If CI failed, investigate the actual logs and fix that failure first. One coherent change per commit.
- Run relevant local tests before pushing; use cargo test --locked and targeted regression tests. Validate Windows, Linux and macOS in CI. Keep workflows consolidated; reuse existing CI rather than adding redundant workflows.
- After each completed CI (pass or fail), update docs/STATUS.md with run link, tested SHA, verified outcomes, outstanding issues and next step. Keep this file and AGENTS.md synchronized with project rules. Documentation-only commits under docs/ do not trigger existing push CI; AGENTS.md currently is not excluded.
- For substantial changes, provide a verified Windows x64 test installer before requesting merge approval. Use scripts/package-win.ps1 and the existing build pipeline; validate executable and SHA-256, record app and bundled extension revisions. Keep delivery and release names version-free (MusicKioku-Setup.exe, MusicKioku-Portable.zip, MusicKioku-Source.zip). Do not publish a test build as a release.
- Do not create schedules or recurring checks unless expressly requested. Report actual work, blockers, and what remains unverified.

## Audio invariants
- Preserve bit-perfect mode, FLAC quality, Balanced/Deep Buffer playback settings and audio output behavior. Do not confuse file transfer buffering with decoder/device buffers.
- Keep audio prefetch limited to one upcoming track with existing 256 MiB speculative retention budget.
- Preserve verified Hi-Res behavior in src/stream.rs: eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB fills while paused; six range workers, small startup/seek blocks, up to 1 MiB coalesced ranges, exact Content-Range and length checks, single-block fallback. Preserve cancellation, memory bounds and seek behavior. Sequential HTTP 200 and oversized/unknown streams do not have identical acceleration guarantees.

## Next task: dependency security maintenance
- Main CI #54 passed; Hi-Res work merged and owner benchmark accepted. Read docs/STATUS.md; no further audio optimization or release update is requested by this handoff.
- Inspect failed Dependabot run https://github.com/Akai-Sin/MusicKioku/actions/runs/49137522878 and the repository's actual advisory. Logs report glib 0.18.5, minimum non-vulnerable version 0.20.0, no compatible update found. GTK3-related Linux dependency graph constrains glib (gtk, tao, wry/webkit2gtk, tray-icon and transitives).
- Start a separate security branch. Use Cargo (including cargo tree --locked --target x86_64-unknown-linux-gnu -i glib@0.18.5) to verify reverse dependencies, advisory ID, affected API and applicable platform. Check current upstream compatible fixes before selecting an approach.
- If no compatible upstream version exists, evaluate an authoritative upstream or distribution backport for the exact affected release. Verify provenance, license, patch applicability and regression tests; consider a narrowly scoped vendored patch only if justified. Do not assume a backport is safe or that it clears Dependabot simply because it compiles. Do not force incompatible lockfile changes, disable alerts or conceal unresolved risk. If no sound fix exists, document the blocker and stop rather than breaking Linux support.
- Follow SECURITY.md: do not publish exploit details or private security information. Keep credentials/runtime data out of Git. Report any remaining advisory status accurately.
- Do not modify stable main, merge the security PR, or publish release assets without owner approval.
