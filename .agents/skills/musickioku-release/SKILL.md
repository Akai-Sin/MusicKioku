---
name: musickioku-release
description: Use for desktop CI diagnosis, preview builds, authorized publication or recovery. The skill grants no publication authority.
---

# CI, packaging and release verification

## When

Use for desktop CI diagnosis, preview builds, authorized publication or recovery. The skill grants no publication authority. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Establish the requested action, exact branch, SHA and [CI scope](../../../docs/operations/CI_CD.md). Check prior runs, repository, author, extension pin and whether the request covers publication.
2. For a preview follow [build instructions](../../../docs/operations/BUILD.md). Inspect BUILD.txt, archive contents, installer architecture, embedded files, extension digests and checksums.
3. Only with explicit publication authorization follow the [release procedure](../../../docs/operations/RELEASE.md). Recheck main immediately before dispatch. Stop writes on failure and compare live state with the verified artifact before considering a retry.
4. Verify the actual release build with `cargo xtask verify-release DIR SHA`. Check Latest, release ID, author, tag, all public downloads and digests. Record evidence after publication.

## Lessons learned

[Release author](../../../docs/operations/RELEASE.md#release-author) is distinct from the actor and uploader. A later documentation commit can legitimately differ from the tag.

## Never

Do not infer permission from a merge, publish preview files, move a tag manually or create a bot-authored replacement.

## Proof

Report run URL, tested and released revisions, package hashes, author, tag, download results and unverified manual checks. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
