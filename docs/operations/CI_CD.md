# GitHub Actions

[CI](../../.github/workflows/ci.yml) runs on pull requests, pushes to main and manual dispatch. Every run starts with [documentation validation](TESTING.md#documentation-checks) on Linux. The workflow compares the PR head with its merge base or the push SHA with the previous main SHA. It treats renames as deletion and addition.

Only a nonempty diff entirely made up of lowercase `.md` paths skips the platform matrix, including changes to `AGENTS.md` or either README. Images, code, scripts, workflow files and mixed changes run the matrix. A Markdown commit on a code PR still tests the full PR. Manual dispatch and unknown or empty diffs also run the matrix.

| Job | Interpretation |
| --- | --- |
| Check documentation | Run `cargo xtask check-docs` with full history. Structural errors and conflicting checked documentation claims fail CI even when platform builds are skipped. |
| Build & Test | Stable Rust on Windows, Ubuntu 22.04 and macOS. Every platform runs application tests and the separate Rust tool suite, including offline publisher tests. |
| Windows preview installer | Restricted to specific same-repository PR branch names in the workflow. Check the job condition when skipped. |
| [Release](../../.github/workflows/release.yml) | Manual dispatch on `main`. The [Linux and macOS workflow](../../.github/workflows/unix.yml) supplies two Linux package artifacts and a single Universal DMG. Two intermediate executable slices stay in Actions. Assembly combines them with the Windows and source packages into `MusicKioku-Release`. The Ubuntu publisher runs only after verification succeeds and `publish=true` is selected. |

Each same-repository PR on `release/linux-macos` or `release/universal-macos` also runs all four native builds and launch tests. The `build/release-consistency`, `release/linux-macos`, `perf/full-buffer`, `build/rust-xtask` and `fix/default-extension-pair` PR previews include the source archive and check the pinned extension revision. The [preview verifier](../../xtask/src/verify.rs) checks hashes and compares the embedded installer payload with Portable. Main pushes skip this PR preview.

Both Windows workflows fetch installer dependencies with the locked command in [BUILD](BUILD.md#windows-x64-build). The build job has read-only repository access. Only the publication job has `contents: write`. It uses the workflow token to update the [owner-authored release](RELEASE.md#release-author) in place. The actor who runs the workflow and the uploader of an asset can differ from the release author.

## Documentation warnings

When a checked source file changed since the [progress checkpoint](../development/PROGRESS.md#current-state--next-action), a discrepancy with that source raises a warning during normal validation. This allows review of the proposed change before updating approved guidance. GitHub Actions checkouts without the snapshot also warn on source discrepancies. A mismatch with an unchanged source in a checkout with the snapshot fails validation.

Review each warning in the PR and follow the [resolution steps](TESTING.md#resolving-a-discrepancy) after approval and merge. The strict `--main` check runs separately at handoff. Passing CI alone cannot close an outstanding architecture review.

## Before pushing

Check the previous run before a push, merge or dispatch. CI uses per-ref concurrency with cancellation enabled. Avoid overlapping runs. On failure, inspect the failing step and logs at the tested SHA. Keep pre-merge results in Actions or the PR. For branch changes, record relevant outcomes only after owner approval and merge into `main` in [progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md). Follow the [approval rules](../agent/RULES.md).
