use crate::{
    run,
    verify::{self, ASSETS, Hashes},
};
use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde_json::Value;
use std::{env, path::Path};

const MAIN: &str = "refs/heads/main";
const TAG: &str = "MusicKioku";
const TAG_REF: &str = "refs/tags/MusicKioku";
const REPO: &str = "Akai-Sin/MusicKioku";

trait Remote {
    fn revision(&self, r: &str) -> Result<String>;
    fn release(&self) -> Result<Value>;
    fn upload(&mut self, path: &Path) -> Result<()>;
    fn move_tag(&mut self, old: &str, sha: &str) -> Result<()>;
    fn finalize(&mut self, sha: &str, notes: &str) -> Result<()>;
}
struct Github;
fn valid_sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|x| x.is_ascii_digit() || matches!(x, b'a'..=b'f'))
}
impl Remote for Github {
    fn revision(&self, r: &str) -> Result<String> {
        let raw = run("git", &["ls-remote", "--refs", "origin", r])?;
        let (sha, name) = raw.split_once('\t').context("missing remote ref")?;
        ensure!(valid_sha(sha) && name == r, "unexpected remote ref");
        Ok(sha.to_owned())
    }
    fn release(&self) -> Result<Value> {
        let pages: Vec<Vec<Value>> = serde_json::from_str(&run(
            "gh",
            &[
                "api",
                "--paginate",
                "--slurp",
                &format!("repos/{REPO}/releases?per_page=100"),
            ],
        )?)?;
        let mut matches = pages.into_iter().flatten().filter(|r| r["tag_name"] == TAG);
        let r = matches.next().context("missing owner release")?;
        ensure!(matches.next().is_none(), "duplicate stable release");
        Ok(r)
    }
    fn upload(&mut self, path: &Path) -> Result<()> {
        run(
            "gh",
            &[
                "release",
                "upload",
                TAG,
                "--repo",
                REPO,
                path.to_str().context("invalid asset path")?,
                "--clobber",
            ],
        )?;
        Ok(())
    }
    fn move_tag(&mut self, old: &str, sha: &str) -> Result<()> {
        run(
            "git",
            &[
                "push",
                &format!("--force-with-lease={TAG_REF}:{old}"),
                "origin",
                &format!("{sha}:{TAG_REF}"),
            ],
        )?;
        Ok(())
    }
    fn finalize(&mut self, sha: &str, notes: &str) -> Result<()> {
        run(
            "gh",
            &[
                "release",
                "edit",
                TAG,
                "--repo",
                REPO,
                "--title",
                TAG,
                "--target",
                sha,
                "--notes",
                notes,
                "--draft=false",
                "--prerelease=false",
            ],
        )?;
        Ok(())
    }
}

fn release_notes(previous: &str) -> String {
    let intro = "MusicKioku is a lightweight, native YouTube Music and Spotify desktop client built in Rust, focused on high-quality audio, smooth playback, and extensibility.";
    let root = format!("https://github.com/{REPO}");
    let text = previous.replace("\r\n", "\n");
    let change = Regex::new(r"(?i)^##[ \t]+what['’]s[ \t]+new[ \t]*$").unwrap();
    let mut tail = String::new();
    let mut skip = false;
    for line in text.lines().skip_while(|l| l.trim_end() != "## Features") {
        if line.starts_with("## ") || line.starts_with("##\t") {
            skip = change.is_match(line);
        }
        if !skip {
            tail.push_str(line);
            tail.push('\n');
        }
    }
    if tail.is_empty() {
        tail = format!(
            r#"## Features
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

MusicKioku is an unofficial third-party client and is not affiliated with YouTube, Google, or Spotify."#
        );
    }
    let mut rows = String::new();
    for name in &ASSETS[3..ASSETS.len() - 1] {
        if !tail.contains(&format!("[{name}]")) {
            let platform = if name.contains("macos") {
                "macOS"
            } else {
                "Linux"
            };
            let arch = if name.contains("arm64") || name.contains("aarch64") {
                "ARM64"
            } else {
                "x64"
            };
            rows.push_str(&format!(
                "| [{name}]({root}/releases/download/{TAG}/{name}) | {platform} {arch} |\n"
            ));
        }
    }
    tail = tail.replacen(
        "| [MusicKioku-Source.zip]",
        &format!("{rows}| [MusicKioku-Source.zip]"),
        1,
    );
    if !tail.contains("**Linux**") {
        tail = tail.replacen("## Installation\n", "## Installation\n- **Linux** (Ubuntu 24.04) — install the matching .deb with apt or extract the tar.gz and follow README.txt.\n- **macOS** — choose arm64 for Apple Silicon or x86_64 for Intel. Copy MusicKioku.app from the disk image or ZIP into Applications. Ad-hoc signed only, without Apple notarization. Gatekeeper may block launch.\n", 1);
    }
    let tail = tail.replace("Prebuilt packages target Windows x64. ", "");
    let tail = tail.trim_end().replace(
        &format!("({root}/blob/main/NOTICE.md)"),
        &format!("({root}/blob/main/docs/legal/NOTICE.md)"),
    );
    format!("{intro}\n\n{tail}")
}

fn owner(remote: &impl Remote) -> Result<Value> {
    let r = remote.release()?;
    ensure!(
        r["id"].is_u64()
            && r["draft"] == false
            && r["tag_name"] == TAG
            && r["author"]["login"] == "Akai-Sin"
            && r["author"]["id"] == 199075679,
        "expected public Akai-Sin release"
    );
    Ok(r)
}
fn assets(r: &Value) -> Result<Hashes> {
    let mut out = Hashes::new();
    for asset in r["assets"].as_array().context("missing assets")? {
        let name = asset["name"].as_str().context("missing asset name")?;
        ensure!(
            ASSETS.contains(&name)
                && out
                    .insert(
                        name.into(),
                        asset["digest"].as_str().unwrap_or_default().into()
                    )
                    .is_none(),
            "unexpected or duplicate asset {name}"
        );
    }
    Ok(out)
}
fn publish(remote: &mut impl Remote, dir: &Path, sha: &str, expected: &Hashes) -> Result<()> {
    ensure!(remote.revision(MAIN)? == sha, "main advanced");
    let old = remote.revision(TAG_REF)?;
    ensure!(valid_sha(&old), "missing stable tag");
    let r = owner(remote)?;
    let notes = release_notes(r["body"].as_str().unwrap_or_default());
    let actual = assets(&r)?;
    ensure!(
        remote.revision(TAG_REF)? == old && remote.revision(MAIN)? == sha,
        "refs changed before upload"
    );
    for name in ASSETS {
        if actual.get(name) != expected.get(name) {
            remote.upload(&dir.join(name))?;
        }
    }
    let uploaded = owner(remote)?;
    ensure!(
        uploaded["id"] == r["id"] && assets(&uploaded)? == *expected,
        "uploaded asset verification failed"
    );
    ensure!(
        remote.revision(MAIN)? == sha && remote.revision(TAG_REF)? == old,
        "refs changed during upload"
    );
    if old != sha {
        remote.move_tag(&old, sha)?;
    }
    ensure!(remote.revision(TAG_REF)? == sha, "tag verification failed");
    remote.finalize(sha, &notes)?;
    let result = owner(remote)?;
    ensure!(
        result["id"] == r["id"]
            && result["name"] == TAG
            && result["prerelease"] == false
            && result["body"].as_str().map(str::trim) == Some(notes.trim())
            && assets(&result)? == *expected
            && remote.revision(TAG_REF)? == sha,
        "final verification failed"
    );
    println!(
        "Verified published {TAG}: {sha}, all {} assets match",
        ASSETS.len()
    );
    Ok(())
}
fn context(event: &str, r: &str, enabled: &str, repo: &str, sha: &str) -> Result<()> {
    ensure!(
        event == "workflow_dispatch"
            && r == MAIN
            && enabled == "true"
            && repo == REPO
            && valid_sha(sha),
        "publication requires explicit main dispatch in {REPO}"
    );
    Ok(())
}
pub fn dispatch(dir: &Path) -> Result<()> {
    let sha = env::var("GITHUB_SHA")?;
    context(
        &env::var("GITHUB_EVENT_NAME")?,
        &env::var("GITHUB_REF")?,
        &env::var("RELEASE_PUBLISH")?,
        &env::var("GITHUB_REPOSITORY")?,
        &sha,
    )?;
    ensure!(
        run("git", &["rev-parse", "HEAD"])? == sha,
        "publisher checkout mismatch"
    );
    let sums = verify::release(dir, &sha)?;
    publish(&mut Github, &dir.canonicalize()?, &sha, &sums)
}
#[cfg(test)]
mod tests;
