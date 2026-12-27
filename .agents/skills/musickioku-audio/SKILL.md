---
name: musickioku-audio
description: Use for playback stalls, decoder startup, retention, seeking and output routing in MusicKioku Desktop.
---

# Playback and buffering

## When

Use for playback stalls, decoder startup, retention, seeking and output routing in MusicKioku Desktop. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Trace the current playback generation from [backend](../../../src/backend.rs) through [stream](../../../src/stream.rs) to [output](../../../src/audio.rs). Identify the affected stage before editing.
2. Classify the response as independent ranges, segments or sequential HTTP. Check declared length, duration, active reader and preload state against [transfer policy](../../../docs/architecture/AUDIO_ENGINE.md#transfer-policy).
3. Check the boundary and one byte over, a short final block, pause, forward and backward seeks, track replacement and cancellation. Track the upcoming stream separately.
4. Run `cargo test --locked stream::tests` and the applicable [device checks](../../../docs/operations/TESTING.md#manual-windows-checks).

## Lessons learned

[Paused fill](../../../docs/development/PROGRESS.md#full-buffer-verification) exercises retained seeks. A contiguous reserve can shrink after a seek even if total buffered bytes stay high. Check for a gap before diagnosing a slow provider.

## Never

Do not trade Bit-Perfect or FLAC fidelity for startup speed, change device presets to mask transfer stalls, or describe a single response as parallel ranges.

## Proof

Report revision, transport, format, observed bytes or timings, test counts and missing device checks. Separate controlled results from live observations. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
