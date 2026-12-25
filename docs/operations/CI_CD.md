# GitHub Actions

[CI](../../.github/workflows/ci.yml) runs on pull requests, pushes to main and manual dispatch. Push and PR filters ignore changes confined to `README.md` and `docs/**`. Changes to `docs/CONTRIBUTING.md` and `docs/development/CHANGELOG.md` fall under that filter. Changes to `AGENTS.md` at the repository root still trigger CI. A PR evaluates its full diff, so another progress commit can repeat the run.

| Job | Interpretation |
| --- | --- |
| Build & Test | Stable Rust on Windows, Ubuntu 22.04 and macOS. Ubuntu also runs the offline publication suite. |
| Windows preview installer | Restricted to specific same-repository PR branch names in the workflow. Check the job condition when skipped. |
| [Release](../../.github/workflows/release.yml) | Manual dispatch on `main`. The Windows job builds the `MusicKioku-Windows` artifact. The Ubuntu publisher runs only after the build succeeds and `publish=true` is selected. |

The build job has read-only repository access. Only the publication job has `contents: write`. It uses the workflow token to update the [owner-authored release](RELEASE.md#release-author) in place. The actor who runs the workflow and the uploader of an asset can differ from the release author.

Check the previous run before a push, merge or dispatch. CI uses per-ref concurrency with cancellation enabled. Avoid overlapping runs. On failure, inspect the failing step and logs at the tested SHA. Keep pre-merge results in Actions or the PR. For branch changes, record relevant outcomes only after owner approval and merge into `main` in [progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md). Follow the [approval rules](../agent/RULES.md).
