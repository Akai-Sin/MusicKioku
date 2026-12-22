# Audio engine

## From a queue entry to the device

1. [Backend](../../src/backend.rs) coordinates playback in `start_playback`. A playback generation identifies the current request. [Extension resolution](EXTENSIONS.md) can supply the stream.
2. [Stream transport](../../src/stream.rs) fills a shared buffer. Range responses and sequential HTTP 200 responses use different paths.
3. [Audio](../../src/audio.rs) connects decoded sources to the player and output. Preserve Bit-Perfect routing, FLAC quality, volume, Balanced and Deep Buffer settings. Transfer block sizes do not configure the device buffer.
4. On seek, skip or interruption, check the generation, cancel obsolete work and verify the new position. A stalled response must release on cancellation. Drain the final short block before EOF and report a truncated declared body as a failure.

## Transfer policy

For direct 24-bit FLAC at 48–96 kHz with a known size up to 256 MiB, playback can fill and retain the whole track while paused. Six workers fetch ranges. Startup and seek use small blocks. Coalesced requests reach 1 MiB. Validate Content-Range coordinates, total size and returned length. Fall back to single blocks when large requests fail.

Sequential HTTP 200 uses `stream_200_into_shared`. Unknown sizes and oversized streams do not carry the same acceleration guarantee. See [stream regressions](../operations/TESTING.md).

## Queue lifetime

`plan_prefetch` tracks the generation and ticket. Changing the next entry cancels the old prefetched buffer. A warm source reference for another candidate does not authorize a second audio download. Keep one upcoming track and a 256 MiB speculative retention budget. Check the transition from speculative to active playback separately from a cold start.
