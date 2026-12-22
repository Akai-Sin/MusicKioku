"""Publish the existing version-free release from an explicit main dispatch.

The build job has read-only permissions; only the publication job can write.
No live GitHub writes occur during regression tests.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile

TAG = "MusicKioku"
TAG_REF = f"refs/tags/{TAG}"
MAIN_REF = "refs/heads/main"
EXT = "c349ad06f6fbdfb402e5714dcc324d4505924387"
PAYLOADS = ("MusicKioku-Setup.exe", "MusicKioku-Portable.zip", "MusicKioku-Source.zip")
ASSETS = (*PAYLOADS, "SHA256SUMS.txt")


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def sha256(path):
    # Ubuntu 22.04's Python 3.10 does not provide hashlib.file_digest.
    digest = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def validate_context(env):
    require(env.get("GITHUB_EVENT_NAME") == "workflow_dispatch"
            and env.get("GITHUB_REF") == MAIN_REF
            and env.get("RELEASE_PUBLISH") == "true",
            "Publication requires an explicit main workflow dispatch")
    sha = env.get("GITHUB_SHA", "")
    require(re.fullmatch(r"[0-9a-f]{40}", sha), "Invalid build revision")
    return sha


def verify_local(directory, sha):
    directory = Path(directory)
    require({p.name for p in directory.iterdir()} == set(ASSETS) | {"BUILD.txt"},
            "Unexpected artifact contents")
    require(all((directory / n).is_file() for n in (*ASSETS, "BUILD.txt")),
            "Missing artifact files")
    provenance = (directory / "BUILD.txt").read_text(encoding="ascii").splitlines()
    require(provenance == [f"MusicKioku commit: {sha}", f"Bundled extensions commit: {EXT}",
                           "Windows x64 release build"], "Build provenance mismatch")
    expected = {}
    for line in (directory / "SHA256SUMS.txt").read_text(encoding="ascii").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "Malformed checksum")
        digest, name = match.groups()
        require(name in PAYLOADS and name not in expected, "Unexpected or duplicate checksum")
        expected[name] = digest
    require(set(expected) == set(PAYLOADS), "Incomplete checksum manifest")
    for name, digest in expected.items():
        require(sha256(directory / name) == digest, f"Checksum mismatch: {name}")
    expected["SHA256SUMS.txt"] = sha256(directory / "SHA256SUMS.txt")
    for name in PAYLOADS[1:]:
        with zipfile.ZipFile(directory / name) as z:
            require(z.testzip() is None, f"Invalid archive: {name}")
            require(not any(Path(n).name == "BUILD.txt" for n in z.namelist()),
                    "Internal build metadata leaked into distribution")
            if name == PAYLOADS[2]:
                require(z.comment == sha.encode("ascii"), "Source archive revision mismatch")
    with (directory / PAYLOADS[0]).open("rb") as f:
        header = f.read(64)
        require(len(header) == 64 and header[:2] == b"MZ", "Invalid installer")
        f.seek(int.from_bytes(header[60:64], "little"))
        require(f.read(6) == b"PE\0\0\x64\x86", "Expected Windows x64 installer")
    return expected


def run(*args):
    return subprocess.check_output(args, text=True).strip()


class Github:
    def __init__(self, repo):
        self.repo = repo

    def ref(self, ref):
        lines = run("git", "ls-remote", "--refs", "origin", ref).splitlines()
        require(len(lines) <= 1, f"Ambiguous remote ref: {ref}")
        if not lines:
            return ""
        sha, name = lines[0].split()
        require(name == ref and re.fullmatch(r"[0-9a-f]{40}", sha), "Invalid remote ref")
        return sha

    def current_release(self):
        # Listing also finds a draft release left by a failed first publication.
        pages = json.loads(run("gh", "api", "--paginate", "--slurp",
                               f"repos/{self.repo}/releases?per_page=100"))
        matches = [r for page in pages for r in page if r["tag_name"] == TAG]
        require(len(matches) <= 1, "Multiple releases for the stable tag")
        return matches[0] if matches else None

    def move_tag(self, old, sha):
        if old != sha:
            run("git", "push", f"--force-with-lease={TAG_REF}:{old}",
                "origin", f"{sha}:{TAG_REF}")
        require(self.ref(TAG_REF) == sha, "Remote tag verification failed")

    def create_draft(self, sha, notes):
        run("gh", "release", "create", TAG, "--repo", self.repo, "--verify-tag",
            "--target", sha, "--title", TAG, "--draft", "--notes", notes)

    def upload(self, path):
        run("gh", "release", "upload", TAG, "--repo", self.repo, str(path), "--clobber")

    def finalize(self, sha, notes):
        # Pass notes as a single argument, never interpolate them into a shell.
        run("gh", "release", "edit", TAG, "--repo", self.repo, "--title", TAG,
            "--target", sha, "--notes", notes, "--draft=false", "--prerelease=false")


def release_notes(repo, sha, old, run_id, previous):
    root = f"https://github.com/{repo}"
    provenance = (f"[Source commit]({root}/commit/{sha}) · "
                  f"[Bundled extensions](https://github.com/vtungo7/ytm-rs-extensions/commit/{EXT}) · "
                  f"[Windows packaging]({root}/actions/runs/{run_id})")
    # Preserve the established feature/download/install/license sections.
    # Replace stale change/provenance text instead of appending old build links.
    intro = "MusicKioku is a lightweight, native YouTube Music and Spotify desktop client built in Rust, focused on high-quality audio, smooth playback, and extensibility."
    changes = (f"[Changes since the previous release]({root}/compare/{old}...{sha})"
               if old and old != sha else f"[Browse source changes]({root}/commits/{sha})")
    if old == sha and "## What's new" in previous:
        # Retrying the same revision can preserve the existing change description.
        section = previous.split("## What's new", 1)[1].split("## Features", 1)[0]
        lines = [line for line in section.strip().splitlines()
                 if not line.startswith("[Source commit]")]
        if any(lines):
            changes = "\n".join(lines).strip()
    if "\n## Features" in previous:
        tail = "## Features" + previous.split("\n## Features", 1)[1]
        # Older releases link to the former root-level attribution file.
        tail = tail.replace(f"({root}/blob/main/NOTICE.md)", f"({root}/blob/main/docs/legal/NOTICE.md)")
    else:
        tail = f"""## Features
- Native YouTube Music and Spotify integration.
- Bit-Perfect audio where supported and lossless streaming via supported extensions.
- One-track preloading, synchronized lyrics, themes and desktop media controls.

## Downloads
| File | Description |
| --- | --- |
| [MusicKioku-Setup.exe]({root}/releases/download/{TAG}/MusicKioku-Setup.exe) | Windows x64 installer |
| [MusicKioku-Portable.zip]({root}/releases/download/{TAG}/MusicKioku-Portable.zip) | Windows x64 portable application |
| [MusicKioku-Source.zip]({root}/releases/download/{TAG}/MusicKioku-Source.zip) | Source code |
| [SHA256SUMS.txt]({root}/releases/download/{TAG}/SHA256SUMS.txt) | SHA-256 checksums |

## Installation
Run the installer or extract the portable ZIP and launch MusicKioku.exe. Back up existing application data before updating.

## License
[GPL-3.0-only]({root}/blob/main/LICENSE). See [NOTICE.md]({root}/blob/main/docs/legal/NOTICE.md) for upstream acknowledgements.

MusicKioku is an unofficial third-party client and is not affiliated with YouTube, Google, or Spotify."""
    return f"{intro}\n\n## What's new\n\n{changes}\n\n{provenance}\n\n{tail}"


def remote_assets(release):
    assets = release.get("assets", [])
    result = {a["name"]: a.get("digest") for a in assets}
    require(len(result) == len(assets) and set(result) <= set(ASSETS),
            "Unexpected release assets; refusing to delete unrelated files")
    return result


def publish(github, directory, sha, expected, repo, run_id):
    require(github.ref(MAIN_REF) == sha, "main advanced; rebuild before publishing")
    old = github.ref(TAG_REF)
    release = github.current_release()
    if release:
        require(old or release.get("draft"), "Existing public release has no stable tag")
        remote_assets(release)
    notes = release_notes(repo, sha, old, run_id, (release or {}).get("body") or "")
    if not release:
        require(not old or old == sha, "Existing tag without release targets a different commit")
        github.move_tag(old, sha)
        github.create_draft(sha, notes)
        release = github.current_release()
        require(release is not None and release.get("draft"), "Draft creation failed")
        old = sha
    release_id = release["id"]
    require(github.ref(TAG_REF) == old and github.ref(MAIN_REF) == sha,
            "Remote refs changed during release preparation")
    actual = remote_assets(release)
    expected_remote = {name: f"sha256:{digest}" for name, digest in expected.items()}
    for name in ASSETS:
        if actual.get(name) != expected_remote[name]:
            github.upload(Path(directory) / name)
    release = github.current_release()
    require(release is not None and release["id"] == release_id
            and remote_assets(release) == expected_remote, "Uploaded asset verification failed")
    require(github.ref(MAIN_REF) == sha and github.ref(TAG_REF) == old,
            "Remote refs changed during upload")
    github.move_tag(old, sha)
    github.finalize(sha, notes)
    release = github.current_release()
    require(release is not None and release["id"] == release_id
            and release["name"] == TAG and not release["draft"] and not release["prerelease"]
            and release["tag_name"] == TAG and release["body"].strip() == notes.strip()
            and remote_assets(release) == expected_remote and github.ref(TAG_REF) == sha,
            "Final release verification failed")
    print(f"Verified published {TAG}: {sha}, all four assets match")


def main():
    sha = validate_context(os.environ)
    directory = Path(sys.argv[1])
    require(run("git", "rev-parse", "HEAD") == sha, "Publisher checkout mismatch")
    expected = verify_local(directory, sha)
    publish(Github(os.environ["GITHUB_REPOSITORY"]), directory, sha, expected,
            os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_RUN_ID"])


if __name__ == "__main__":
    main()
