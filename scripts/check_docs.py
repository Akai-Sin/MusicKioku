"""Check first-party desktop documentation with Python 3.10+ (standard library)."""

import argparse
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
TIERS = (
    "AGENTS agent/RULES development/PROGRESS development/TASKS",
    "agent/WORKFLOW agent/SKILLS operations/ENVIRONMENT operations/BUILD operations/TESTING operations/CI_CD operations/RELEASE",
    "product/REQUIREMENTS product/BEHAVIOR architecture/ARCHITECTURE architecture/AUDIO_ENGINE architecture/EXTENSIONS architecture/UI_UX architecture/PERFORMANCE architecture/SECURITY",
    "README development/CHANGELOG architecture/DECISIONS product/ROADMAP development/KNOWN_ISSUES development/RESEARCH",
)


def scan(path, errors):
    anchors, links = set(), []
    fence = None
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        where = f"{path.relative_to(ROOT)}:{number}"
        if fence:
            if re.fullmatch(r" {0,3}" + fence[0] + "{" + str(len(fence)) + r",}\s*", line):
                fence = None
            continue
        if match := re.match(r" {0,3}(`{3,}|~{3,})", line):
            fence = match[1]
            continue
        if re.match(r"^#{1,6}[^#\s]", line):
            errors.append(f"{where}: missing space after heading marker")
        if line.startswith(("<<<<<<< ", ">>>>>>> ")):
            errors.append(f"{where}: conflict marker")
        if match := re.match(r"^#{1,6} +(.+)", line):
            title = re.sub(r"\[([^]]+)\]\([^)]+\)", r"\1", match[1])
            slug = re.sub(r"[^\w -]", "", title.lower().strip()).replace(" ", "-")
            anchor, suffix = slug, 0
            while anchor in anchors:
                suffix += 1
                anchor = f"{slug}-{suffix}"
            anchors.add(anchor)
        line = re.sub(r"`[^`]+`", "", line)
        if re.search(r"\]\([^)]*$", line):
            errors.append(f"{where}: unterminated link")
        if "]()" in line:
            errors.append(f"{where}: empty link")
        for url in re.findall(r"""(?:\]\(|(?:src|href)=["'])([^)"'\s]+)""", line):
            parts = urlsplit(url)
            if parts.scheme or parts.netloc:
                continue
            target = (path.parent / unquote(parts.path)).resolve() if parts.path else path
            links.append((where, target, unquote(parts.fragment)))
    if fence or not anchors:
        errors.append(f"{path.name}: unclosed fence or missing heading")
    return anchors, links


def check():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--main", help="fetched main ref to compare with the recorded snapshot")
    args = parser.parse_args()
    errors = []
    entry = ROOT / "AGENTS.md"
    paths = [entry, ROOT / "README.md", *sorted((ROOT / "docs").rglob("*.md"))]
    for path in (entry, ROOT / "README.md"):
        if not path.is_file():
            parser.error(f"Missing {path.name}")
    pages = {path: scan(path, errors) for path in paths}
    links = [link for _, refs in pages.values() for link in refs]
    for where, target, fragment in links:
        if not target.is_relative_to(ROOT) or not target.exists():
            errors.append(f"{where}: missing or external path {target.name}")
        elif fragment and target in pages and fragment not in pages[target][0]:
            errors.append(f"{where}: missing {target.name}#{fragment}")

    sections = re.split(r"^## ", entry.read_text(encoding="utf-8"), flags=re.M)
    for i, tier in enumerate(TIERS, 1):
        section = sections[i] if i < len(sections) else ""
        if not section.startswith(f"{i}. ") or f"({len(tier.split())})" not in section.splitlines()[0]:
            errors.append(f"AGENTS.md: missing tier {i}")
        for name in tier.split():
            path = name + ".md" if "/" not in name else "docs/" + name + ".md"
            if ROOT / path not in pages or (name != "AGENTS" and f"]({path})" not in section):
                errors.append(f"AGENTS.md: check tier {i} route to {path}")

    required = {
        "agent/RULES": ["project-wide-guidelines", "documentation-after-merge"],
        "agent/WORKFLOW": ["update-matrix", "pr-handoff", "definition-of-done"],
        "development/PROGRESS": ["current-state--next-action"],
        "development/TASKS": ["open-and-pending", "completed"],
    }
    for name, headings in required.items():
        anchors, _ = pages.get(ROOT / f"docs/{name}.md", (set(), []))
        for heading in headings:
            if heading not in anchors:
                errors.append(f"{name}: missing #{heading}")

    progress = ROOT / "docs/development/PROGRESS.md"
    state = progress.read_text(encoding="utf-8").split("\n## ")[1:2] if progress.exists() else []
    state = "".join(state)
    for field in ("Main SHA", "Release", "CI", "Completed", "Missing checks", "Blockers", "Next action"):
        if f"**{field}**" not in state:
            errors.append(f"PROGRESS.md: missing {field} in first section")
    sha = re.search(r"\*\*Main SHA\*\*.*?`([a-f0-9]{40})`", state)
    if not sha:
        errors.append("PROGRESS.md: missing full main SHA")
    elif f"/compare/{sha[1]}...main" not in state:
        errors.append("PROGRESS.md: comparison URL disagrees with main SHA")
    elif args.main:
        git = ["git", "-C", str(ROOT)]
        ref = subprocess.run(
            git + ["rev-parse", "--verify", "--end-of-options", args.main + "^{commit}"],
            capture_output=True, text=True,
        )
        if ref.returncode:
            parser.error("Cannot resolve --main. Fetch the requested ref first.")
        head = ref.stdout.strip()
        baseline = sha[1]
        if subprocess.run(git + ["merge-base", "--is-ancestor", baseline, head]).returncode:
            errors.append("Snapshot is absent or diverged. Fetch history and reconcile.")
        elif head != baseline:
            changed = subprocess.check_output(git + ["diff", "--name-only", baseline, head],
                                              text=True).splitlines()
            print("Review commits since snapshot:", baseline, "to", head)
            if any(not (p.endswith(".md") and (p.startswith("docs/") or p == "README.md"))
                   for p in changed):
                errors.append("Changes outside docs/ and README.md since snapshot. Recheck status.")
    else:
        print("Freshness not checked. Use --main origin/main after fetching.")
    print(f"{len(paths)} documents, {len(links)} local references, {len(errors)} errors")
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(check())
