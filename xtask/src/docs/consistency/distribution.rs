use super::*;
use crate::verify::ASSETS;

const RELEASE: &str = "docs/operations/RELEASE.md";
const ENVIRONMENT: &str = "docs/operations/ENVIRONMENT.md";
const FETCH: &str = "cargo fetch --locked --manifest-path installer_win/Cargo.toml";

fn filenames(text: &str) -> Result<Vec<&str>> {
    let file = Regex::new(
        r"MusicKioku[-_][A-Za-z0-9_.-]+\.(?:exe|zip|deb|tar\.gz|dmg)\b|SHA256SUMS\.txt",
    )?;
    let mut found: Vec<_> = file.find_iter(text).map(|m| m.as_str()).collect();
    found.sort_unstable();
    Ok(found)
}

pub(super) fn check(pages: &Pages, workflow: &str) -> Result<()> {
    let notes = crate::publish::release_notes("");
    let downloads = section(&notes, "Downloads")?.trim();
    let mut expected = ASSETS;
    expected.sort_unstable();
    ensure!(
        filenames(downloads)? == expected,
        "publisher links differ from verified assets"
    );
    let guide = section(pages.get(RELEASE).context(RELEASE)?, "Downloads")?;
    ensure!(
        guide.trim() == downloads,
        "{RELEASE}: Downloads must match the publisher, including labels, CPU rows and URLs"
    );

    let count = format!("{} version-free downloads", ASSETS.len());
    ensure!(
        pages[REQUIREMENTS]
            .lines()
            .any(|line| line.starts_with("| Distribution |") && line.contains(&count)),
        "{REQUIREMENTS}: expected {count}"
    );
    for (path, title) in [(EN, "Installation"), (VI, "Cài đặt")] {
        let installation = section(&pages[path], title).context(path)?;
        ensure!(
            filenames(installation)? == expected,
            "{path}: list each verified download once under {title}"
        );
        for (platform, names) in [
            ("Windows", &ASSETS[..2]),
            ("Linux", &ASSETS[3..7]),
            ("macOS", &ASSETS[7..8]),
        ] {
            for name in names {
                ensure!(
                    installation
                        .lines()
                        .any(|line| line.contains(platform) && line.contains(name)),
                    "{path}: expected {name} under {platform}"
                );
            }
        }
        for token in ["x64", "ARM64", "Apple Silicon", "Intel", "Gatekeeper"] {
            ensure!(
                installation.contains(token),
                "{path}: missing {token} in {title}"
            );
        }
    }
    let environment = pages.get(ENVIRONMENT).context(ENVIRONMENT)?;
    let mut targets = HashSet::new();
    for row in workflow
        .lines()
        .filter(|s| s.trim().starts_with("- {runner:") && s.contains("platform:"))
    {
        let mut fields = row
            .trim()
            .trim_start_matches("- {")
            .trim_end_matches('}')
            .split(", ");
        let runner = fields
            .next()
            .and_then(|s| s.strip_prefix("runner: "))
            .context("native runner")?;
        let platform = fields
            .next()
            .and_then(|s| s.strip_prefix("platform: "))
            .context("native platform")?;
        let arch = fields
            .next()
            .and_then(|s| s.strip_prefix("arch: "))
            .context("native architecture")?;
        let prefix = format!("| {platform} | `{arch}` | `{runner}` |");
        ensure!(
            environment
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .count()
                == 1,
            "{ENVIRONMENT}: missing or duplicate {prefix}"
        );
        ensure!(targets.insert((platform, arch)), "duplicate native target");
    }
    ensure!(
        targets.len() == 4
            && environment
                .lines()
                .filter(|s| s.starts_with("| linux |") || s.starts_with("| macos |"))
                .count()
                == targets.len(),
        "review native runner matrix"
    );
    Ok(())
}

pub(super) fn locked_fetch(text: &str) -> Result<()> {
    let mut commands = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("cargo fetch ") && line.contains("installer_win"));
    ensure!(
        commands.next() == Some(FETCH) && commands.next().is_none(),
        "expected one {FETCH}"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_assets_and_wrong_labels() {
        let notes = crate::publish::release_notes("");
        let downloads = section(&notes, "Downloads").unwrap();
        let mut expected = ASSETS;
        expected.sort_unstable();
        assert_eq!(filenames(downloads).unwrap(), expected);
        assert_ne!(
            filenames(&downloads.replace("MusicKioku_arm64.deb", "MusicKioku_amd64.deb")).unwrap(),
            expected
        );
        assert!(locked_fetch(FETCH).is_ok());
        assert!(locked_fetch(&FETCH.replace("--locked ", "")).is_err());
    }

    #[test]
    fn detects_drift_in_current_guides_and_matrix() {
        let notes = crate::publish::release_notes("");
        let installation = "Windows MusicKioku-Setup.exe MusicKioku-Portable.zip x64\nLinux MusicKioku_amd64.deb MusicKioku_arm64.deb ARM64 MusicKioku-Portable-linux-x86_64.tar.gz MusicKioku-Portable-linux-aarch64.tar.gz\nmacOS MusicKioku-macOS.dmg Apple Silicon Intel Gatekeeper\nMusicKioku-Source.zip SHA256SUMS.txt";
        let workflow = include_str!("../../../../.github/workflows/unix.yml");
        let pages = Pages::from([
            (RELEASE.into(), notes),
            (REQUIREMENTS.into(), "| Distribution | 9 version-free downloads |".into()),
            (EN.into(),format!("# English\n## Installation\n{installation}")),
            (VI.into(),format!("# Vietnamese\n## Cài đặt\n{installation}")),
            (ENVIRONMENT.into(), "| linux | `x86_64` | `ubuntu-24.04` |\n| linux | `aarch64` | `ubuntu-24.04-arm` |\n| macos | `arm64` | `macos-15` |\n| macos | `x86_64` | `macos-15-intel` |".into()),
        ]);
        check(&pages, workflow).unwrap();
        for (path, from, to) in [
            (RELEASE, "[Exe]", "[EXE]"),
            (REQUIREMENTS, "9 version-free", "four version-free"),
            (EN, "MusicKioku-macOS.dmg", "MusicKioku-macos-arm64.dmg"),
            (VI, "MusicKioku_arm64.deb", "MusicKioku_amd64.deb"),
            (ENVIRONMENT, "macos-15-intel", "macos-15"),
        ] {
            let mut changed = pages.clone();
            changed.insert(path.into(), pages[path].replace(from, to));
            assert!(check(&changed, workflow).is_err(), "{path}");
        }
        assert!(check(&pages, &workflow.replace("arch: aarch64", "arch: x86_64")).is_err());
    }
}
