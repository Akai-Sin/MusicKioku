---
name: musickioku-quality
description: Use for code review, test planning, regressions and performance comparisons across desktop modules.
---

# Regression review and performance

## When

Use for code review, test planning, regressions and performance comparisons across desktop modules. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Compare the exact base and head. Map each changed behavior to [acceptance criteria](../../../docs/product/REQUIREMENTS.md), its owner and one failure case.
2. Review cancellation, concurrent access, resource lifetime, compatibility and platform gates. Reproduce the failure on the base when feasible.
3. Run [targeted tests](../../../docs/operations/TESTING.md) and the relevant full suite. Confirm filters select tests. Distinguish skipped, ignored, failed and unavailable checks.
4. For measurements follow [performance](../../../docs/architecture/PERFORMANCE.md). Match builds, hardware, providers, tracks and cache state. Record failures and variation alongside timings.

## Lessons learned

[Prior measurements](../../../docs/development/RESEARCH.md) have limited scope. A provider trace omits catalog preparation. Compare the same start and end events before claiming a speedup.

## Never

Do not change thresholds to hide regressions, infer Windows results from Linux, or claim a green job proves untested behavior.

## Proof

Give findings by severity, file and symbol, reproducer, expected versus actual behavior, revision, commands, results and residual risk. Say explicitly when no defect was found. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
