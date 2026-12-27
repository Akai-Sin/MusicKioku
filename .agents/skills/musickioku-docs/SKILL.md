---
name: musickioku-docs
description: Use for documentation updates, architecture impact reviews, handoffs and owner-approved skill maintenance.
---

# Documentation consistency and handoff

## When

Use for documentation updates, architecture impact reviews, handoffs and owner-approved skill maintenance. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Read the [four core files](../../../AGENTS.md), verify main and classify the work as a direct correction, pending proposal, approved merge or publication.
2. Follow the [update matrix](../../../docs/agent/WORKFLOW.md#update-matrix). Search both languages for the previous value and its synonyms. Trace claims back to symbols and tests. Check changed defaults, exceptions, unit conversions and overrides.
3. Keep proposed changes in the PR until approved and merged. For a skill change check [lifecycle and selection](../../../docs/agent/SKILLS.md#skill-lifecycle) and a neighboring task that should skip the skill.
4. Run `cargo xtask check-docs` and `git diff --check`. Inspect the resulting diff and GitHub revision. Review [handoff evidence](../../../docs/agent/WORKFLOW.md#pr-handoff).

## Lessons learned

Use the [Full Buffer review](../../../docs/operations/TESTING.md#architecture-review-example) to distinguish a broader retention policy from unchanged batching. Search for old scope as well as old numbers.

## Never

Do not rewrite historical results as current tests, duplicate volatile constants in skills, or treat a valid link as proof of a claim.

## Proof

Record claim owner, old and new scope, impacted paths, reason for unchanged pages, source and test links, revision, CI and unresolved discrepancies. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
