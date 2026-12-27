---
name: musickioku-security
description: Use for desktop trust boundaries, sensitive data, dependency changes and packaging hygiene.
---

# Security and dependency review

## When

Use for desktop trust boundaries, sensitive data, dependency changes and packaging hygiene. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Identify which data crosses a boundary and who can read it. Check [security](../../../docs/architecture/SECURITY.md) and [privacy](../../../docs/legal/PRIVACY.md).
2. Inspect the affected manifest, lockfile, target dependency graph and vendored overrides. For authorized maintenance run `cargo tree --locked` for the target and record the audit database revision when auditing.
3. Compare local patches with the sources identified in [NOTICE](../../../docs/legal/NOTICE.md). Verify affected tests, including `cargo test --locked gtk_variant_string_iteration` on Linux for the GTK backport.
4. Inspect changed logs, archives and screenshots for runtime data. Follow [private reporting](../../../docs/SECURITY.md) for sensitive findings.

## Lessons learned

The [GLib backport](../../../docs/architecture/SECURITY.md#manual-dependency-maintenance) is a path dependency. Registry results alone cannot establish the contents of that copy.

## Never

Do not include secrets, signed URLs or personal paths in evidence. Do not re-enable dependency automation or discard compatibility patches without approval.

## Proof

Report target, dependency versions, evidence for patch provenance, sanitized checks, unresolved warnings and limitations. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
