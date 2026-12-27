# Skills by task

Choose the smallest matching set after the [four core files](../../AGENTS.md). Open only the relevant instructions and references. Without a skill loader, follow the linked Markdown directly. A selection never starts another agent or authorizes work.

| Skill | Selection |
| --- | --- |
| [musickioku-audio](../../.agents/skills/musickioku-audio/SKILL.md) | Use for playback stalls, decoder startup, retention, seeking and output routing in MusicKioku Desktop. |
| [musickioku-extensions](../../.agents/skills/musickioku-extensions/SKILL.md) | Use for provider selection, hook deadlines, catalog refresh, bundled extensions and strict FLAC downloads. |
| [musickioku-ui](../../.agents/skills/musickioku-ui/SKILL.md) | Use for egui state, themes, translated controls, icons and real desktop screenshots. |
| [musickioku-quality](../../.agents/skills/musickioku-quality/SKILL.md) | Use for code review, test planning, regressions and performance comparisons across desktop modules. |
| [musickioku-security](../../.agents/skills/musickioku-security/SKILL.md) | Use for desktop trust boundaries, sensitive data, dependency changes and packaging hygiene. |
| [musickioku-release](../../.agents/skills/musickioku-release/SKILL.md) | Use for desktop CI diagnosis, preview builds, authorized publication or recovery. The skill grants no publication authority. |
| [musickioku-docs](../../.agents/skills/musickioku-docs/SKILL.md) | Use for documentation updates, architecture impact reviews, handoffs and owner-approved skill maintenance. |

For a stalled transfer start with audio. For a delay before a source is selected start with extensions. Add quality for a controlled comparison. Use docs when reconciling the resulting claims. A docs-only task does not need release permissions.

## Skill lifecycle

1. Record a repeatable gap in the PR or conversation. Identify the failing case, evidence, applicable revisions and exceptions. Keep a one-off workaround out of shared instructions.
2. Search this index, [decisions](../architecture/DECISIONS.md), [known issues](../development/KNOWN_ISSUES.md), [research](../development/RESEARCH.md) and [tests](../operations/TESTING.md). Prefer improving an existing skill. Link to the evidence in Lessons learned. Keep fixed operations in reviewed tools.
3. Present the proposed diff, triggers, overlap and any permission implications. Obtain owner approval before adopting a creation, revision, consolidation or retirement. Follow [branch rules](RULES.md#authority-and-coordination). Never self-approve.
4. Keep one directory per skill with a matching lowercase hyphenated name and a one-line description in the front matter. Use the five sections When, Steps, Lessons learned, Never and Proof. Check one matching and one unrelated task, validate links and update this index together with the skill.
5. Record the reviewed revision in Git. Revisit affected skills on architecture changes. Remove obsolete guidance and fix inbound links when retiring a skill. Consider extracting supporting material around 6 KB only when it adds distinct evidence.
