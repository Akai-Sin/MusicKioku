"""Offline release regression tests; fake GitHub, no network or credentials."""
import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest
import zipfile

spec = importlib.util.spec_from_file_location("publisher", Path(__file__).with_name("publish-release.py"))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
OLD = "a" * 40
NEW = "b" * 40
REPO = "owner/MusicKioku"
EXPECTED = {name: str(i) * 64 for i, name in enumerate(p.ASSETS, 1)}


class FakeGithub:
    def __init__(self, old=OLD, existing=True):
        self.refs = {p.MAIN_REF: NEW, p.TAG_REF: old}
        self.release = {"author": {"id": p.PUBLISHER_ID, "login": "Akai-Sin"},
                        "id": 1, "name": p.TAG, "tag_name": p.TAG, "draft": False,
                        "prerelease": False, "body": "old notes", "assets": []} if existing else None
        self.calls = []
        self.bad_digest = False

    def ref(self, name):
        return self.refs[name]

    def current_release(self):
        return self.release

    def move_tag(self, old, sha):
        assert self.refs[p.TAG_REF] == old
        self.calls.append(("tag", old, sha))
        self.refs[p.TAG_REF] = sha

    def upload(self, path):
        self.calls.append(("upload", path.name))
        self.release["assets"] = [a for a in self.release["assets"] if a["name"] != path.name]
        self.release["assets"].append({"name": path.name, "digest": "sha256:" +
                                       ("f" * 64 if self.bad_digest else EXPECTED[path.name])})

    def finalize(self, sha, notes):
        self.calls.append(("finalize", sha))
        self.release.update(body=notes, draft=False, prerelease=False)


class ReleaseTests(unittest.TestCase):
    def publish(self, gh):
        p.publish(gh, Path("."), NEW, EXPECTED, REPO)

    def test_notice_link_in_new_and_preserved_release_notes(self):
        root = f"https://github.com/{REPO}/blob/main"
        old = f"[NOTICE.md]({root}/NOTICE.md)"
        current = f"[NOTICE.md]({root}/docs/legal/NOTICE.md)"
        fresh = p.release_notes(REPO, "")
        self.assertIn(current, fresh)
        previous = f"Intro\n## Features\nExisting text\n## License\n{old}"
        notes = p.release_notes(REPO, previous)
        self.assertTrue(notes.endswith(f"## Features\nExisting text\n## License\n{current}"))
        self.assertNotIn(old, notes)

    def test_notes_keep_public_sections_and_downloads_on_update_and_retry(self):
        gh = FakeGithub()
        self.publish(gh)
        notes = gh.release["body"]
        self.assertEqual([line for line in notes.splitlines() if line.startswith("## ")],
                         ["## Features", "## Downloads", "## Installation", "## License"])
        for asset in p.ASSETS:
            self.assertIn(f"https://github.com/{REPO}/releases/download/{p.TAG}/{asset}", notes)
        self.assertNotIn("/commits/", notes)
        self.publish(gh)
        self.assertEqual(gh.release["body"], notes)

    def test_update_and_retry_remove_legacy_changes_without_losing_custom_text(self):
        fresh = p.release_notes(REPO, "")
        custom = fresh.replace("## Features", "## Features\n- Custom feature")
        for heading in ("## What's new", "## What’s New"):
            legacy = f"{heading}\nOld notes\n[Source commit](old)\n\n"
            for location in ("## Features", "## Installation", None):
                for tag in (OLD, NEW):
                    with self.subTest(heading=heading, location=location, tag=tag):
                        gh = FakeGithub(old=tag)
                        body = (custom.replace(location, legacy + location) if location
                                else custom + "\n\n" + legacy)
                        gh.release["body"] = body.replace("\n", "\r\n")
                        self.publish(gh)
                        self.assertEqual(gh.release["body"], custom)

    def test_existing_release_moves_tag_after_asset_verification(self):
        gh = FakeGithub()
        self.publish(gh)
        self.assertEqual(gh.calls[:4], [("upload", n) for n in p.ASSETS])
        self.assertEqual(gh.calls[4:], [("tag", OLD, NEW), ("finalize", NEW)])
        self.assertNotIn("/compare/", gh.release["body"])
        self.assertNotIn("## What's new", gh.release["body"])
        self.assertEqual(gh.release["body"], p.release_notes(REPO, ""))

    def test_checksum_mismatch_does_not_move_existing_tag(self):
        gh = FakeGithub()
        gh.bad_digest = True
        with self.assertRaisesRegex(RuntimeError, "asset verification"):
            self.publish(gh)
        self.assertEqual(gh.ref(p.TAG_REF), OLD)
        self.assertFalse(any(c[0] == "finalize" for c in gh.calls))

    def test_rejects_stale_main_and_unrelated_assets_without_writes(self):
        gh = FakeGithub()
        gh.refs[p.MAIN_REF] = OLD
        with self.assertRaises(RuntimeError):
            self.publish(gh)
        self.assertEqual(gh.calls, [])
        gh = FakeGithub()
        gh.release["assets"] = [{"name": "unrelated.zip", "digest": ""}]
        with self.assertRaises(RuntimeError):
            self.publish(gh)
        self.assertEqual(gh.calls, [])

    def test_missing_or_draft_release_blocks_all_writes(self):
        for gh in (FakeGithub(existing=False), FakeGithub(old="", existing=False), FakeGithub()):
            if gh.release:
                gh.release["draft"] = True
            with self.assertRaisesRegex(RuntimeError, "Akai-Sin"):
                self.publish(gh)
            self.assertEqual(gh.calls, [])

    def test_wrong_or_missing_author_blocks_all_writes(self):
        for author in (None, {}, {"id": 1, "login": "github-actions[bot]"},
                       {"id": 1, "login": "Akai-Sin"},
                       {"id": p.PUBLISHER_ID, "login": "other"}):
            with self.subTest(author=author):
                gh = FakeGithub()
                gh.release["author"] = author
                with self.assertRaisesRegex(RuntimeError, "Akai-Sin"):
                    self.publish(gh)
                self.assertEqual(gh.calls, [])

    def test_idempotent_retry(self):
        gh = FakeGithub()
        self.publish(gh)
        self.assertFalse(gh.release["draft"])
        self.assertEqual(gh.ref(p.TAG_REF), NEW)
        gh.calls.clear()
        self.publish(gh)
        self.assertFalse(any(c[0] == "upload" for c in gh.calls))

    def test_requires_explicit_main_dispatch(self):
        env = {"GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_REF": p.MAIN_REF,
               "GITHUB_SHA": NEW, "RELEASE_PUBLISH": "true"}
        self.assertEqual(p.validate_context(env), NEW)
        for key, value in [("GITHUB_EVENT_NAME", "push"), ("GITHUB_REF", "refs/heads/dev"),
                           ("RELEASE_PUBLISH", "false")]:
            with self.assertRaises(RuntimeError):
                p.validate_context(dict(env, **{key: value}))

    def test_sha256_multiple_chunks_and_empty_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "payload.bin"
            for data in (b"", b"abc", bytes(range(256)) * 8193 + b"tail"):
                with self.subTest(size=len(data)):
                    path.write_bytes(data)
                    self.assertEqual(p.sha256(path), hashlib.sha256(data).hexdigest())

    def test_local_checksums_and_source_revision(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            exe = bytearray(128)
            exe[:2] = b"MZ"
            exe[60:64] = (64).to_bytes(4, "little")
            exe[64:70] = b"PE\0\0\x64\x86"
            (d / p.PAYLOADS[0]).write_bytes(exe)
            for name in p.PAYLOADS[1:]:
                with zipfile.ZipFile(d / name, "w") as z:
                    z.writestr("example.txt", "test")
                    if name == p.PAYLOADS[2]:
                        z.comment = NEW.encode()
            (d / "BUILD.txt").write_text(f"MusicKioku commit: {NEW}\nBundled extensions commit: {p.EXT}\nWindows x64 release build\n", encoding="ascii")
            def manifest():
                (d / "SHA256SUMS.txt").write_text("\n".join(
                    hashlib.sha256((d / n).read_bytes()).hexdigest() + "  " + n
                    for n in p.PAYLOADS), encoding="ascii")
            manifest()
            self.assertEqual(set(p.verify_local(d, NEW)), set(p.ASSETS))
            with zipfile.ZipFile(d / p.PAYLOADS[2], "a") as z:
                z.comment = OLD.encode()
            manifest()
            with self.assertRaisesRegex(RuntimeError, "Source archive revision"):
                p.verify_local(d, NEW)
            (d / p.PAYLOADS[0]).write_bytes(b"corrupt")
            with self.assertRaisesRegex(RuntimeError, "Checksum mismatch"):
                p.verify_local(d, NEW)


if __name__ == "__main__":
    unittest.main()
