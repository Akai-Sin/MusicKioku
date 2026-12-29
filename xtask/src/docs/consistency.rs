//! Validate current claims independently of link validity. Historical release
//! notes and measurements are evidence for their own revisions only.
mod distribution;
use super::*;
use std::collections::BTreeMap;

pub(super) type Pages = BTreeMap<String, String>;
const AUDIO: &str = "docs/architecture/AUDIO_ENGINE.md";
const BEHAVIOR: &str = "docs/product/BEHAVIOR.md";
const REQUIREMENTS: &str = "docs/product/REQUIREMENTS.md";
const EN: &str = "README.md";
const VI: &str = "docs/readme/README_vi.md";
const INDEX: &str = "docs/agent/SKILLS.md";

pub(super) fn documentation(path: &str) -> bool {
    matches!(path, "README.md" | "AGENTS.md")
        || (path.ends_with(".md")
            && (path.starts_with("docs/") || path.starts_with(".agents/skills/")))
}

fn section<'a>(page: &'a str, title: &str) -> Result<&'a str> {
    let mut matches = page
        .split("\n## ")
        .filter_map(|s| s.split_once('\n'))
        .filter(|(heading, _)| *heading == title);
    let (_, body) = matches
        .next()
        .with_context(|| format!("missing section {title}"))?;
    ensure!(
        matches.next().is_none() && !body.trim().is_empty(),
        "duplicate or empty section {title}"
    );
    Ok(body)
}

fn skills(pages: &Pages) -> Result<()> {
    let index = pages.get(INDEX).context(INDEX)?;
    let name = Regex::new("^musickioku-[a-z0-9]+(-[a-z0-9]+)*$")?;
    let mut count = 0;
    for (path, page) in pages {
        let Some(dir) = path
            .strip_prefix(".agents/skills/")
            .and_then(|p| p.strip_suffix("/SKILL.md"))
        else {
            continue;
        };
        ensure!(name.is_match(dir), "{path}: invalid skill directory");
        let mut lines = page.lines();
        ensure!(
            lines.next() == Some("---") && lines.next() == Some(&format!("name: {dir}")),
            "{path}: name must match directory"
        );
        let desc = lines
            .next()
            .and_then(|s| s.strip_prefix("description: "))
            .unwrap_or("")
            .trim();
        ensure!(
            !desc.is_empty() && lines.next() == Some("---"),
            "{path}: expected a one-line description"
        );
        let row = format!("| [{dir}](../../{path}) | {desc} |");
        ensure!(
            index.lines().filter(|s| *s == row).count() == 1,
            "{INDEX}: missing, duplicate or stale entry for {dir}"
        );
        for heading in ["When", "Steps", "Lessons learned", "Never", "Proof"] {
            section(page, heading).with_context(|| path.clone())?;
        }
        count += 1;
    }
    ensure!(
        count > 0 && index.matches("](../../.agents/skills/").count() == count,
        "{INDEX}: skill inventory mismatch"
    );
    Ok(())
}

// Restrict comparisons to the owning section or row. A matching value in
// another paragraph or a fenced example must not mask a stale claim.
fn number(text: &str, pattern: &str) -> Result<u64> {
    let re = Regex::new(pattern)?;
    let mut matches = re.captures_iter(text);
    let m = matches
        .next()
        .with_context(|| format!("missing value for {pattern}"))?;
    ensure!(matches.next().is_none(), "ambiguous value for {pattern}");
    Ok(m[1].parse()?)
}

fn require(text: &str, phrases: &[&str]) -> Result<()> {
    for phrase in phrases {
        ensure!(text.contains(phrase), "missing or changed claim '{phrase}'");
    }
    Ok(())
}

fn transfer(pages: &Pages, policy: &str) -> Result<()> {
    let limit = number(policy, r"\b(\d+) MiB per track").context(AUDIO)?;
    let workers = number(policy, r"\b(\d+) workers per stream")?;
    ensure!(
        limit > 0
            && workers > 0
            && limit.checked_mul(2) == Some(number(policy, r"\b(\d+) MiB of compressed payload")?),
        "{AUDIO}: check per-track and combined limits"
    );
    require(
        policy,
        &[
            "Full Buffer applies across formats",
            "prime 1 second of decoded frames",
            "Downloads continue while paused",
            "Larger seekable tracks use a sliding window",
            "independent ranges or segments",
            "Sequential HTTP 200 uses a single response",
            "rejects transfers over the limit",
            "Only eligible direct 24-bit FLAC at 48–96 kHz",
        ],
    )
    .context(AUDIO)?;
    for (path, cap, threads, scope) in [
        (
            EN,
            r"\b(\d+) MiB per track",
            r"\b(\d+) workers",
            [
                "across formats",
                "Downloads continue while paused",
                "independent ranges or segments",
                "HTTP 200 transfer uses one response",
            ],
        ),
        (
            VI,
            r"\b(\d+) MiB mỗi bài",
            r"\b(\d+) luồng",
            [
                "mọi định dạng",
                "tiếp tục tải khi tạm dừng",
                "có thể tải độc lập",
                "HTTP 200, ứng dụng chỉ dùng một phản hồi",
            ],
        ),
    ] {
        let mut bullets = pages[path]
            .lines()
            .filter(|s| s.starts_with("- **Full Buffer**"));
        let claim = bullets
            .next()
            .with_context(|| format!("{path}: missing Full Buffer"))?;
        ensure!(bullets.next().is_none(), "{path}: duplicate Full Buffer");
        require(claim, &scope).context(path)?;
        for (pattern, expected, unit) in
            [(cap, limit, "MiB per track"), (threads, workers, "workers")]
        {
            let actual = number(claim, pattern).context(path)?;
            ensure!(
                actual == expected,
                "{path}: {actual} {unit} conflicts with {expected} in {AUDIO}"
            );
        }
    }
    for (path, claim) in [
        (
            BEHAVIOR,
            "continues filling eligible tracks across formats while paused",
        ),
        (
            REQUIREMENTS,
            "Apply Full Buffer across formats. Keep filling during pause",
        ),
        ("docs/architecture/ARCHITECTURE.md", "[Full Buffer]"),
        ("docs/architecture/PERFORMANCE.md", "[Full Buffer]"),
        (
            "docs/development/KNOWN_ISSUES.md",
            "per-track limit across formats",
        ),
        ("docs/product/ROADMAP.md", "Full Buffer across formats"),
        ("docs/operations/TESTING.md", "[Full Buffer]"),
    ] {
        ensure!(
            pages.get(path).is_some_and(|p| p
                .lines()
                .any(|s| s.contains(claim) && s.contains("AUDIO_ENGINE.md#transfer-policy"))),
            "{path}: reconcile '{claim}' with {AUDIO}#transfer-policy"
        );
    }
    require(
        &pages[BEHAVIOR],
        &[
            "one upcoming track",
            "Oversized seekable tracks use a sliding window",
            "Over-budget sequential responses fail",
        ],
    )
    .context(BEHAVIOR)?;
    let decisions = "docs/architecture/DECISIONS.md";
    ensure!(
        pages.get(decisions).is_some_and(|p| p
            .lines()
            .any(|s| s.starts_with("| Adopted |") && s.contains("Full Buffer across formats"))),
        "{decisions}: review the adopted Full Buffer scope"
    );
    Ok(())
}

fn defaults(pages: &Pages) -> Result<()> {
    let extensions = "docs/architecture/EXTENSIONS.md";
    require(
        &pages[extensions],
        &[
            "`audio.lossless.flac` before `aura.eclipse.tigro`",
            "Both start enabled",
        ],
    )
    .context(extensions)?;
    for (file, order) in [
        (
            EN,
            "**Lossless FLAC** first and **Aura Eclipse · Nuvola** second, both enabled",
        ),
        (
            VI,
            "**Lossless FLAC** đứng đầu và **Aura Eclipse · Nuvola** đứng thứ hai. Cả hai đều bật",
        ),
        (BEHAVIOR, "Lossless FLAC #1 and Aura Eclipse · Nuvola #2"),
        (
            REQUIREMENTS,
            "Lossless FLAC and Aura Eclipse · Nuvola by default, enabled in that order",
        ),
    ] {
        ensure!(
            pages[file].contains(order),
            "{file}: reconcile bundled defaults with {extensions}"
        );
    }
    let ui = "docs/architecture/UI_UX.md";
    let selection = section(&pages[ui], "Search selection")?;
    for (file, text) in [(ui, selection), (BEHAVIOR, pages[BEHAVIOR].as_str())] {
        require(
            text,
            &[
                "top search field",
                "current cover",
                "Missing artwork restores gray",
            ],
        )
        .context(file)?;
    }
    Ok(())
}

// Compare the documented units with integer constants. Deliberately accept
// only literal products and seconds. New expressions require explicit review.
fn stream(policy: &str, source: &str) -> Result<()> {
    let constants = Regex::new(r"(?m)^\s*const (\w+): (?:usize|u64|Duration) = (.+?);")?;
    let block = number(policy, r"\b(\d+) KiB subsequent")?;
    for (key, pattern, scale) in [
        ("FIRST", r"\b(\d+) KiB first", 1024),
        ("BLOCK", r"\b(\d+) KiB subsequent", 1024),
        ("WORKERS", r"\b(\d+) workers per stream", 1),
        ("FULL_BUFFER_MAX", r"\b(\d+) MiB per track", 1024 * 1024),
        ("RESERVE", r"\b(\d+) seconds of contiguous", 1),
        (
            "HIRES_RANGE_BATCH",
            r"coalesced requests up to (\d+) MiB",
            1024,
        ),
    ] {
        let mut values = constants.captures_iter(source).filter(|m| &m[1] == key);
        let m = values.next().with_context(|| format!("missing {key}"))?;
        ensure!(values.next().is_none(), "ambiguous {key}");
        let expr = &m[2];
        let raw = expr
            .strip_prefix("Duration::from_secs(")
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(expr);
        let factor = if key == "HIRES_RANGE_BATCH" { block } else { 1 };
        let actual = raw
            .split('*')
            .try_fold(factor, |a: u64, b| a.checked_mul(b.trim().parse().ok()?))
            .with_context(|| format!("review expression for {key}"))?;
        let expected = number(policy, pattern)?
            .checked_mul(scale)
            .context("invalid transfer size")?;
        ensure!(
            expected == actual,
            "{AUDIO}: {key} implies {actual}, documented {expected} in normalized units"
        );
    }
    Ok(())
}

fn bundle(build: &str, json: &str) -> Result<()> {
    let pins: serde_json::Value = serde_json::from_str(json)?;
    ensure!(
        pins.as_object().is_some_and(|map| map.len() == 2),
        "review bundled pair"
    );
    for (id, label) in [
        ("audio.lossless.flac", "Lossless FLAC"),
        ("aura.eclipse.tigro", "Aura Eclipse · Nuvola"),
    ] {
        let version = pins[id]["version"].as_str().context(id)?;
        let re = Regex::new(&format!(r"{} (\d+\.\d+\.\d+)\b", regex::escape(label)))?;
        let matched = re
            .captures(build)
            .with_context(|| format!("missing {label} version"))?;
        ensure!(
            &matched[1] == version,
            "docs/operations/BUILD.md: {label} version disagrees with {id}"
        );
    }
    Ok(())
}

fn review_areas(diff: &str) -> Vec<&'static str> {
    let mut areas = vec![];
    for (prefixes, pages) in [
        (
            &["src/", "Cargo.", "docs/architecture/", "docs/product/"][..],
            "ARCHITECTURE, DECISIONS, REQUIREMENTS, BEHAVIOR, TESTING, both READMEs",
        ),
        (
            &[
                "src/stream",
                "src/audio",
                "src/backend",
                "src/hls",
                "src/dash",
                "docs/architecture/AUDIO",
                "docs/architecture/PERFORMANCE",
            ],
            "AUDIO_ENGINE, PERFORMANCE, KNOWN_ISSUES, audio skill",
        ),
        (
            &[
                "src/ext",
                "src/download",
                "src/backend",
                "scripts/default-extensions",
                "docs/architecture/EXTENSIONS",
            ],
            "EXTENSIONS, SECURITY, BUILD, extensions skill",
        ),
        (
            &[
                "src/ui",
                "src/theme",
                "src/appicon",
                "locales/",
                "docs/architecture/UI",
            ],
            "UI_UX, TRANSLATING, ui skill",
        ),
        (
            &[
                "src/vault",
                "src/login",
                "src/proxy",
                "src/windows_paths",
                "Cargo.",
                "docs/architecture/SECURITY",
            ],
            "SECURITY, PRIVACY, NOTICE, security skill",
        ),
        (
            &[
                ".github/",
                "scripts/",
                "installer_win/",
                "xtask/",
                "docs/operations/",
            ],
            "BUILD, CI_CD, TESTING, RELEASE, release skill",
        ),
        (
            &["AGENTS.md", ".agents/", "docs/agent/"],
            "AGENTS, RULES, WORKFLOW, SKILLS, docs skill",
        ),
    ] {
        if diff
            .lines()
            .any(|file| prefixes.iter().any(|p| file.starts_with(p)))
        {
            areas.push(pages);
        }
    }
    if areas.is_empty() && diff.lines().any(|p| !documentation(p)) {
        areas.push("unmapped paths: review the entire update matrix");
    }
    areas
}

pub(super) fn check(
    root: &Path,
    pages: &Pages,
    sha: &str,
    strict: bool,
    errors: &mut Vec<String>,
) -> Result<()> {
    let build = "docs/operations/BUILD.md";
    for path in [
        EN,
        VI,
        BEHAVIOR,
        REQUIREMENTS,
        AUDIO,
        build,
        "docs/architecture/EXTENSIONS.md",
        "docs/architecture/UI_UX.md",
    ] {
        ensure!(
            pages.contains_key(path),
            "missing current policy page {path}"
        );
    }
    let policy = section(&pages[AUDIO], "Transfer policy").context(AUDIO)?;
    for result in [skills(pages), transfer(pages, policy), defaults(pages)] {
        if let Err(error) = result {
            errors.push(format!("{error:#}"));
        }
    }

    // Project rules defer documentation of implementation changes until merge.
    // Compare every time. Only a pending source revision can defer a mismatch
    // to handoff, where --main also verifies ancestry and snapshot freshness.
    let diff = run(
        "git",
        &[
            "-C",
            root.to_str().context("invalid root path")?,
            "diff",
            "--name-only",
            "--no-renames",
            sha,
            "HEAD",
            "--",
        ],
    )
    .ok();
    if let Some(paths) = &diff {
        if paths.lines().any(|path| !documentation(path)) {
            println!(
                "Implementation changed since the documentation checkpoint. Record affected claims and reasons for retained guidance, then verify the approved merge with check-docs --main."
            );
        }
        for area in review_areas(paths) {
            println!(
                "Review since {sha}: {area} (docs/agent/WORKFLOW.md#architecture-consistency-review)"
            );
        }
    } else {
        println!(
            "Snapshot diff unavailable. Review the full architecture matrix. Checking all current claims."
        );
    }
    let unix = fs::read_to_string(root.join(".github/workflows/unix.yml"))?;
    for (path, result) in [
        (
            "xtask/src/docs/consistency/distribution.rs",
            distribution::check(pages, &unix),
        ),
        (
            "docs/operations/BUILD.md",
            distribution::locked_fetch(&fs::read_to_string(root.join(build))?),
        ),
        (
            ".github/workflows/ci.yml",
            distribution::locked_fetch(&fs::read_to_string(root.join(".github/workflows/ci.yml"))?),
        ),
        (
            ".github/workflows/release.yml",
            distribution::locked_fetch(&fs::read_to_string(
                root.join(".github/workflows/release.yml"),
            )?),
        ),
        (
            "src/stream.rs",
            stream(policy, &fs::read_to_string(root.join("src/stream.rs"))?),
        ),
        (
            "scripts/default-extensions.json",
            bundle(
                &pages[build],
                &fs::read_to_string(root.join("scripts/default-extensions.json"))?,
            ),
        ),
    ] {
        if let Err(error) = result {
            let pending = diff.as_ref().map_or_else(
                || std::env::var_os("GITHUB_ACTIONS").is_some(),
                |paths| paths.lines().any(|s| s == path),
            );
            let message = format!("{path}: {error:#}");
            if !strict && pending {
                println!(
                    "::warning::Pending architecture review. Run check-docs --main after synchronization. {message}"
                );
            } else {
                errors.push(message);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
