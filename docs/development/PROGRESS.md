# Desktop progress

## 2026-12-22 · Extension Resolution preview

[CI #79](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344) at `5fa6bbe01fb3a2bb21ab6bc2b6218823fceb6db5` passed with 947 Windows, 946 Ubuntu and 940 macOS tests. Each platform ignored 48 tests and had zero failures. Eight offline publication tests and four installer tests passed. The regression suite covered identical concurrent lookups, cancellation, source exclusions, source pinning and HTTP 200 probes that do not wait for EOF.

The [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344/artifacts/17514288500) bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Artifact ZIP SHA-256 `89df47a66e23eeaf12699547491ac4a4b44d3e961df9fca3b023c1248e99af22`. The workflow checked the installer PE header. [PR #17 checks](https://github.com/Akai-Sin/MusicKioku/pull/17/checks) track the subsequent packaging verification for the same application source. Record the exact artifact tested. Manual playback, latency comparison and owner approval remain pending.

MusicKioku Desktop is officially released and in active development. The owner authorized a separate preview branch, `perf/extension-resolution-preview`, from `744cd2cba165231d1c986e42105e5874bf13e60e`. This supersedes the earlier deferral. The public build remains unchanged. See [preview checks](../operations/TESTING.md) and [tasks](TASKS.md).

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

After each completed run, record its link, tested SHA, platform outcomes, failures or skips, limitations and next step. Link manual observations to the exact preview tested. Update [tasks](TASKS.md) and follow the [workflow](../agent/WORKFLOW.md).
