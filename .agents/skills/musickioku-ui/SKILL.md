---
name: musickioku-ui
description: Use for egui state, themes, translated controls, icons and real desktop screenshots.
---

# Native interface and localization

## When

Use for egui state, themes, translated controls, icons and real desktop screenshots. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Locate the affected widget in [UI](../../../src/ui/) and trace the state owner, persisted preferences and localization keys. Review [interaction rules](../../../docs/architecture/UI_UX.md).
2. Exercise light and dark themes, normal and minimum widths, missing art and rapid transitions. Check neighboring controls for leaked styles.
3. For captures use a [separate profile](../../../docs/operations/ENVIRONMENT.md#profile-location-and-backup). Verify the requested track, source, displayed values and privacy before capture. For live playback evidence, wait for all requested buffer states or leave the image unchanged.
4. Run matching tests such as `cargo test --locked search_selection` or `cargo test --locked i18n`. Check both README captions against the actual frames.

## Lessons learned

[Song Info capture history](../../../docs/architecture/UI_UX.md#readme-screenshots) distinguishes local measurements from a live provider. A native frame alone cannot establish the source of its data.

## Never

Do not populate telemetry by hand, present a mock as live playback, publish account data or overwrite the owner’s profile.

## Proof

List revision, OS, scale, theme, profile type, data origin, test results and unverified screens. State whether each capture used live playback. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
