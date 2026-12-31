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
    fn remove_legacy(&mut self, id: u64) -> Result<()>;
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
    fn remove_legacy(&mut self, id: u64) -> Result<()> {
        run(
            "gh",
            &[
                "api",
                "--method",
                "DELETE",
                &format!("repos/{REPO}/releases/assets/{id}"),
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

pub(crate) fn release_notes(previous: &str) -> String {
    let intro = "🎶 MusicKioku is a lightweight, native YouTube Music and Spotify desktop client built in Rust, focused on high-quality audio, smooth playback, and extensibility.";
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
    let features = tail.split("## Downloads").next().unwrap_or_default().trim();
    let features = if features.is_empty() {
        r#"## Features
- 🎵 Native YouTube Music and Spotify integration.
- 🎧 Bit-Perfect audio with DSP bypass and hardware sample-rate matching where supported.
- 💿 Lossless FLAC streaming and downloads via supported extensions.
- 🔀 AutoMix, crossfade, adaptive next-track preloading, and real-time audio information.
- 🎨 Synchronized lyrics, customizable themes, and ten selectable application icons.
- 🧩 Git-based extension support and desktop media controls."#
    } else {
        features
    };
    let license = tail
        .split_once("## License")
        .map(|(_, text)| text.trim())
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            format!(
                r#"⚖️ Licensed under [GPL-3.0-only]({root}/blob/main/LICENSE). See [NOTICE.md]({root}/blob/main/docs/legal/NOTICE.md) for upstream copyright and acknowledgements.

MusicKioku is an unofficial third-party client and is not affiliated with YouTube, Google, or Spotify."#
            )
        });
    let license = license.replace(
        &format!("({root}/blob/main/NOTICE.md)"),
        &format!("({root}/blob/main/docs/legal/NOTICE.md)"),
    );
    let url = format!("{root}/releases/download/{TAG}");
    format!(
        r#"{intro}

{features}

## Downloads

| Platform | Processor | Install | Portable |
| --- | --- | --- | --- |
| Windows | x64 | [Exe]({url}/MusicKioku-Setup.exe) | [Zip]({url}/MusicKioku-Portable.zip) |
| Linux | x64 | [Deb]({url}/MusicKioku_amd64.deb) | [Tar.gz]({url}/MusicKioku-Portable-linux-x86_64.tar.gz) |
| Linux | ARM64 | [Deb]({url}/MusicKioku_arm64.deb) | [Tar.gz]({url}/MusicKioku-Portable-linux-aarch64.tar.gz) |
| macOS | Apple Silicon & Intel | [Universal Dmg]({url}/MusicKioku-macOS.dmg) | — |

📦 [Source code]({url}/MusicKioku-Source.zip) · 🛡️ [SHA-256 checksums]({url}/SHA256SUMS.txt)

## Installation

- 🪟 **Windows** — run the installer or extract the ZIP and launch `MusicKioku.exe`. The installer uses `%LOCALAPPDATA%\MusicKioku` and stores profiles in `%APPDATA%\MusicKioku\data`. Portable profiles live in `data` beside the executable.
- 🐧 **Linux** (Ubuntu 24.04) — install the matching DEB with apt or extract the tar.gz and follow README.txt.
- 🍎 **macOS** — open the Universal DMG and drag MusicKioku into Applications. Ad-hoc signed without Apple notarization. Gatekeeper may block launch.

💡 Updates are manual. Back up your data before switching or reinstalling.

## License
{license}"#
    )
}

// Only the four known Release 24 assets may be retired, by immutable asset ID.
const LEGACY: &[(u64, &str, &str)] = &[
    (
        962729193,
        "MusicKioku-macos-arm64.app.zip",
        "sha256:7f2b3918110e2ba65af234c747aef1fe97597db602dff1695fc25c69df37519b",
    ),
    (
        962729854,
        "MusicKioku-macos-arm64.dmg",
        "sha256:75839e2d825fe128aa9b75f987edddf1c3187e2090913900c3df687088711c8c",
    ),
    (
        962730062,
        "MusicKioku-macos-x86_64.app.zip",
        "sha256:8136c66fff67214d12765162ab41e84afeeb7fbf8a8c699be2f1576dc576d1d5",
    ),
    (
        962731097,
        "MusicKioku-macos-x86_64.dmg",
        "sha256:7b340cacec9de6bd37fb5290a34aac6dce0600d343791860bb72a8843aa0817d",
    ),
];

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
        if let Some(&(id, _, hash)) = LEGACY.iter().find(|(_, n, _)| *n == name) {
            ensure!(
                asset["id"] == id && asset["digest"] == hash,
                "unrecognized legacy asset"
            );
            continue;
        }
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
    // Leave old downloads available until the new DMG, tag and notes are live.
    for asset in result["assets"].as_array().context("missing assets")? {
        if let Some(&(id, _, _)) = LEGACY.iter().find(|(_, n, _)| asset["name"] == *n) {
            remote.remove_legacy(id)?;
        }
    }
    let cleaned = owner(remote)?;
    ensure!(
        cleaned["id"] == r["id"]
            && assets(&cleaned)? == *expected
            && cleaned["assets"]
                .as_array()
                .is_some_and(|items| items.len() == ASSETS.len()),
        "release cleanup failed"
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
