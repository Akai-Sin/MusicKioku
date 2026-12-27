# Research evidence

## Full Buffer evidence

[PR #27 verification](PROGRESS.md#full-buffer-verification) includes paused fill and retained seeks for current and next tracks. The tests establish behavior under controlled conditions. They do not establish provider throughput, live availability or Windows device latency. Compare with the [current policy](../architecture/AUDIO_ENGINE.md#transfer-policy).

## Direct Hi-Res transfer

[CI #53](https://github.com/Akai-Sin/MusicKioku/actions/runs/49140233286) covered the preview and [CI #54](https://github.com/Akai-Sin/MusicKioku/actions/runs/49144989440) covered the merge. The owner found real-world performance satisfactory. No raw throughput values were supplied. The result supports the [bounded implementation](../architecture/AUDIO_ENGINE.md) for eligible direct streams only.

## Sequential responses

[CI #65](https://github.com/Akai-Sin/MusicKioku/actions/runs/49180663432) exercised HTTP 200 short final blocks, pause and seek, speculative retention, truncation and cancellation. These are correctness checks. They provide no provider latency guarantee.

## Interpreting future evidence

Keep observations, test conditions and limitations together. Use [measurement boundaries](../architecture/PERFORMANCE.md) for approved comparisons. Only accepted changes belong in [decisions](../architecture/DECISIONS.md).

## Extension Resolution

Code inspection found catalog requests before checking whether any audio source was eligible, duplicate concurrent metadata lookups and full-body reads during ambiguous audio probes when a server ignored Range. PR #17 addresses these cases. Offline checks cover request sharing, cancellation, exclusions and a stalled HTTP 200 body. Actual provider latency and success rates require manual comparison.
