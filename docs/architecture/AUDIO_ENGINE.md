# Audio engine

## From a queue entry to the device

1. [Backend](../../src/backend.rs) coordinates playback in `start_playback`. A playback generation identifies the current request. [Extension resolution](EXTENSIONS.md) can supply the stream.
2. [Stream transport](../../src/stream.rs) fills a shared buffer. Range responses and sequential HTTP 200 responses use different paths.
3. [Audio](../../src/audio.rs) connects decoded sources to the player and output. Preserve Bit-Perfect routing, FLAC quality, volume, Balanced and Deep Buffer settings. Transfer block sizes do not configure the device buffer.
4. On seek, skip or interruption, check the generation, cancel obsolete work and verify the new position. A stalled response must release on cancellation. Drain the final short block before EOF and report a truncated declared body as a failure.

## Transfer policy

Full Buffer applies across formats. For an incomplete transfer, prime 1 second of decoded frames or the available frames for a shorter track. This is an audio duration, not a wall-clock delay. Give the current track priority until it has 10 seconds of contiguous data ahead or reaches the end. Use segment timings or estimate from duration and bytes. Unknown duration keeps priority while filling. The reserve gates background work. Downloads continue while paused.

Retain up to 256 MiB per track. The current track and one preload can retain 512 MiB of compressed payload together, plus working memory. Seek within retained data without fetching it again. Larger seekable tracks use a sliding window.

Use 6 workers per stream for independent ranges or segments. Byte ranges use a 64 KiB first block and 256 KiB subsequent blocks. Only eligible direct 24-bit FLAC at 48–96 kHz uses coalesced requests up to 1 MiB. Validate range coordinates, total size and returned length. Retry single blocks if larger requests fail.

Sequential HTTP 200 uses a single response through `stream_200_into_shared` and rejects transfers over the limit. See [stream regressions](../operations/TESTING.md).

## Queue lifetime

`plan_prefetch` tracks the generation and ticket. Changing the next entry cancels the old prefetched buffer. A warm source reference for another candidate does not authorize a second audio download. Apply the same [per-track budget](#transfer-policy) to the single preload. Check the transition from speculative to active playback separately from a cold start.

## AutoMix

[Playback transitions](../../src/audio.rs) use complementary sine and cosine gains for an equal-power blend above the bass band. A 140 Hz low-pass filter separates the low end so the outgoing bass fades before the incoming bass rises. The `automix_ramp_applies_equal_power_and_bass_swap` test checks both bands.

When a transition is waiting and a non-feed track starts at the beginning, AutoMix can skip quiet leading audio using a −46 dB threshold. The scan stays within the buffered head after reserving a safety margin. Bit-Perfect playback bypasses AutoMix.
