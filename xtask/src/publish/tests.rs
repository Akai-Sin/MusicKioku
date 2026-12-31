use super::*;
use serde_json::json;

const OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEW: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
struct Fake {
    main: String,
    tag: String,
    r: Value,
    calls: Vec<String>,
    fault: &'static str,
}
fn expected() -> Hashes {
    ASSETS
        .iter()
        .map(|s| (s.to_string(), format!("sha256:{s}")))
        .collect()
}
fn fake() -> Fake {
    Fake {
        main: NEW.into(),
        tag: OLD.into(),
        r: json!({"id":10,"author":{"id":199075679,"login":"Akai-Sin"},"draft":false,"prerelease":false,"name":TAG,"tag_name":TAG,"body":"","assets":[]}),
        calls: vec![],
        fault: "",
    }
}
impl Remote for Fake {
    fn revision(&self, r: &str) -> Result<String> {
        Ok(if r == MAIN {
            self.main.clone()
        } else {
            self.tag.clone()
        })
    }
    fn release(&self) -> Result<Value> {
        Ok(self.r.clone())
    }
    fn upload(&mut self, path: &Path) -> Result<()> {
        let n = path.file_name().unwrap().to_str().unwrap();
        self.calls.push(n.into());
        let digest = if self.fault == "checksum" {
            "bad".into()
        } else {
            format!("sha256:{n}")
        };
        let assets = self.r["assets"].as_array_mut().unwrap();
        assets.retain(|a| a["name"] != n);
        assets.push(json!({"name":n,"digest":digest}));
        match self.fault {
            "owner" => self.r["author"] = Value::Null,
            "release" => self.r["id"] = json!(20),
            "main" => self.main = OLD.into(),
            "tag" => self.tag = NEW.into(),
            _ => {}
        }
        Ok(())
    }
    fn remove_legacy(&mut self, id: u64) -> Result<()> {
        self.calls.push(format!("remove {id}"));
        self.r["assets"]
            .as_array_mut()
            .unwrap()
            .retain(|a| a["id"] != id);
        Ok(())
    }
    fn move_tag(&mut self, old: &str, sha: &str) -> Result<()> {
        assert_eq!(old, self.tag);
        assert_eq!(assets(&self.r)?, expected());
        self.calls.push("tag".into());
        self.tag = sha.into();
        Ok(())
    }
    fn finalize(&mut self, sha: &str, notes: &str) -> Result<()> {
        assert_eq!(self.tag, sha);
        self.calls.push("finalize".into());
        self.r["body"] = json!(notes);
        if self.fault == "final" {
            self.r["author"] = Value::Null;
        }
        Ok(())
    }
}
fn attempt(f: &mut Fake) -> Result<()> {
    publish(f, Path::new("."), NEW, &expected())
}

#[test]
fn verifies_uploads_before_tag_and_retries_without_reupload() {
    let mut f = fake();
    attempt(&mut f).unwrap();
    assert_eq!(&f.calls[..ASSETS.len()], ASSETS);
    assert_eq!(&f.calls[ASSETS.len()..], ["tag", "finalize"]);
    let old = f.r.clone();
    f.calls.clear();
    attempt(&mut f).unwrap();
    assert_eq!(f.calls, ["finalize"]);
    assert_eq!(f.r, old);
    f.r["assets"][1]["digest"] = Value::Null;
    f.calls.clear();
    attempt(&mut f).unwrap();
    assert_eq!(f.calls, [ASSETS[1], "finalize"]);
}
#[test]
fn refuses_wrong_author_or_unpublished_release() {
    for author in [
        Value::Null,
        json!({}),
        json!({"login":"Akai-Sin","id":1}),
        json!({"login":"other","id":199075679}),
    ] {
        let mut f = fake();
        f.r["author"] = author;
        assert!(attempt(&mut f).is_err() && f.calls.is_empty());
    }
    for case in [
        "draft",
        "missing",
        "stale",
        "untagged",
        "extra",
        "duplicate",
    ] {
        let mut f = fake();
        match case {
            "draft" => f.r["draft"] = json!(true),
            "missing" => f.r = Value::Null,
            "stale" => f.main = OLD.into(),
            "untagged" => f.tag.clear(),
            "extra" => f.r["assets"] = json!([{"name":"other.zip"}]),
            _ => f.r["assets"] = json!([{"name":ASSETS[0]},{"name":ASSETS[0]}]),
        }
        assert!(attempt(&mut f).is_err() && f.calls.is_empty(), "{case}");
    }
}
#[test]
fn detects_changes_during_publication() {
    for fault in ["owner", "checksum", "main", "tag", "release", "final"] {
        let mut f = fake();
        f.fault = fault;
        assert!(attempt(&mut f).is_err(), "{fault}");
        if fault != "final" {
            assert_eq!(f.calls, ASSETS);
        }
    }
}
#[test]
fn explicit_main_dispatch_only() {
    assert!(context("workflow_dispatch", MAIN, "true", REPO, NEW).is_ok());
    for (e, r, p, repo, s) in [
        ("push", MAIN, "true", REPO, NEW),
        ("workflow_dispatch", "refs/heads/dev", "true", REPO, NEW),
        ("workflow_dispatch", MAIN, "false", REPO, NEW),
        ("workflow_dispatch", MAIN, "true", "other", NEW),
        ("workflow_dispatch", MAIN, "true", REPO, "bad"),
    ] {
        assert!(context(e, r, p, repo, s).is_err());
    }
}
#[test]
fn keeps_public_sections_and_repairs_notice() {
    let fresh = release_notes("");
    assert_eq!(
        fresh
            .lines()
            .filter(|l| l.starts_with("## "))
            .collect::<Vec<_>>(),
        [
            "## Features",
            "## Downloads",
            "## Installation",
            "## License"
        ]
    );
    for n in ASSETS {
        assert!(fresh.contains(&format!(
            "https://github.com/{REPO}/releases/download/{TAG}/{n}"
        )));
    }
    assert!(!fresh.contains("/compare/") && !fresh.contains("/commits/"));
    assert!(fresh.starts_with("🎶 MusicKioku"));
    for prefix in [
        "- 🎵 ", "- 🎧 ", "- 💿 ", "- 🔀 ", "- 🎨 ", "- 🧩 ", "📦 ", "- 🪟 ", "- 🐧 ",
        "- 🍎 ", "💡 ", "⚖️ ",
    ] {
        let count = fresh.lines().filter(|line| line.starts_with(prefix)).count();
        assert_eq!(count, 1, "expected one line starting with {prefix}");
    }
    assert_eq!(release_notes(&fresh), fresh);
    let custom = fresh.replace("## Features", "## Features\n- custom");
    for heading in ["## What's new", "## What’s New"] {
        for pos in ["## Features", "## Installation", ""] {
            let change = format!("{heading}\nold notes\n\n");
            let old = if pos.is_empty() {
                format!("{custom}\n\n{change}")
            } else {
                custom.replace(pos, &format!("{change}{pos}"))
            };
            let legacy = old
                .replace("docs/legal/NOTICE.md", "NOTICE.md")
                .replace('\n', "\r\n");
            assert!(custom.contains("docs/legal/NOTICE.md"));
            assert_eq!(release_notes(&legacy), custom);
            assert_eq!(release_notes(&custom), custom);
        }
    }
}

#[test]
fn retires_only_pinned_assets_after_verified_publication() {
    let mut f = fake();
    let (id, name, hash) = LEGACY[0];
    f.r["assets"] = json!([{"id":id,"name":name,"digest":"wrong"}]);
    assert!(attempt(&mut f).is_err() && f.calls.is_empty());
    f.r["assets"] = json!([{"id":id,"name":name,"digest":hash}]);
    f.fault = "checksum";
    assert!(attempt(&mut f).is_err());
    assert_eq!(f.calls, ASSETS);
    f.calls.clear();
    f.fault = "";
    attempt(&mut f).unwrap();
    assert_eq!(f.calls.last().unwrap(), &format!("remove {id}"));
    assert_eq!(f.calls[f.calls.len() - 2], "finalize");
    let notes = f.r["body"].as_str().unwrap();
    assert!(!notes.contains(name));
    assert_eq!(notes.matches("Universal Dmg](").count(), 1);
}

#[test]
fn downloads_keep_format_and_cpu_mapping_on_republication() {
    let old = "## Features\n- Keep me\n\n## Downloads\n\n| File | Description |\n\n## License\nGPL";
    let notes = release_notes(old);
    assert!(notes.contains("## Features\n- Keep me"));
    assert!(notes.ends_with("## License\nGPL"));
    let base = format!("https://github.com/{REPO}/releases/download/{TAG}/");
    let downloads = notes
        .split_once("## Downloads\n\n")
        .unwrap()
        .1
        .split_once("\n\n## Installation")
        .unwrap()
        .0
        .replace(&base, "");
    assert_eq!(
        downloads,
        r#"| Platform | Processor | Install | Portable |
| --- | --- | --- | --- |
| Windows | x64 | [Exe](MusicKioku-Setup.exe) | [Zip](MusicKioku-Portable.zip) |
| Linux | x64 | [Deb](MusicKioku_amd64.deb) | [Tar.gz](MusicKioku-Portable-linux-x86_64.tar.gz) |
| Linux | ARM64 | [Deb](MusicKioku_arm64.deb) | [Tar.gz](MusicKioku-Portable-linux-aarch64.tar.gz) |
| macOS | Apple Silicon & Intel | [Universal Dmg](MusicKioku-macOS.dmg) | — |

📦 [Source code](MusicKioku-Source.zip) · 🛡️ [SHA-256 checksums](SHA256SUMS.txt)"#
    );
    assert_eq!(release_notes(&notes), notes);
}
