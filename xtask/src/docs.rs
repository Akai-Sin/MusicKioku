mod consistency;

use crate::run;
use anyhow::{Context, Result, ensure};
use percent_encoding::percent_decode_str;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

const TIERS: [&str; 4] = [
    "AGENTS agent/RULES development/PROGRESS development/TASKS",
    "agent/WORKFLOW agent/SKILLS operations/ENVIRONMENT operations/BUILD operations/TESTING operations/CI_CD operations/RELEASE",
    "product/REQUIREMENTS product/BEHAVIOR architecture/ARCHITECTURE architecture/AUDIO_ENGINE architecture/EXTENSIONS architecture/UI_UX architecture/PERFORMANCE architecture/SECURITY",
    "README development/CHANGELOG architecture/DECISIONS product/ROADMAP development/KNOWN_ISSUES development/RESEARCH",
];
fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}
fn decode(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}
fn freshness(sha: &str, reference: &str) -> Result<()> {
    let head = run(
        "git",
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{commit}}"),
        ],
    )?;
    run("git", &["merge-base", "--is-ancestor", sha, &head])
        .context("snapshot absent or diverged")?;
    let diff = run("git", &["diff", "--no-renames", "--name-only", sha, &head])?;
    ensure!(
        diff.lines().all(consistency::documentation),
        "changes outside documentation since snapshot"
    );
    Ok(())
}

pub fn check(reference: Option<&str>) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .canonicalize()?;
    check_root(root, reference)
}

fn check_root(root: PathBuf, reference: Option<&str>) -> Result<()> {
    let mut paths = vec![root.join("AGENTS.md"), root.join("README.md")];
    collect(&root.join("docs"), &mut paths)?;
    if root.join(".agents/skills").is_dir() {
        collect(&root.join(".agents/skills"), &mut paths)?;
    }
    let mut content = consistency::Pages::new();
    paths.sort();
    let mut pages = HashMap::new();
    let mut links = vec![];
    let mut errors = Vec::new();
    let fence = Regex::new(r"^ {0,3}(~~~+|```+)")?;
    let malformed = Regex::new(r"^#{1,6}[^#\s]")?;
    let heading = Regex::new(r"^#{1,6} +(.+)")?;
    let label = Regex::new(r"\[([^]]+)\]\([^)]+\)")?;
    let punctuation = Regex::new(r"[^\w -]")?;
    let code = Regex::new(r"`[^`]+`")?;
    let unfinished = Regex::new(r"\]\([^)]*$")?;
    let link = Regex::new(r#"(?:\]\(|(?:src|href)=["'])([^)"'\s]+)"#)?;
    let external = Regex::new(r"^(?:[A-Za-z][A-Za-z0-9+.-]*:|//)")?;
    for path in &paths {
        let page = content
            .entry(
                path.strip_prefix(&root)?
                    .to_string_lossy()
                    .replace('\\', "/"),
            )
            .or_default();
        let mut anchors = HashSet::new();
        let mut block: Option<String> = None;
        for (n, line) in fs::read_to_string(path)?.lines().enumerate() {
            let at = format!("{}:{}", path.strip_prefix(&root)?.display(), n + 1);
            if let Some(start) = &block {
                if line.len() - line.trim_start_matches(' ').len() <= 3
                    && line.trim().starts_with(start)
                    && line.trim().bytes().all(|b| b == start.as_bytes()[0])
                {
                    block = None;
                }
                continue;
            }
            if let Some(m) = fence.captures(line) {
                block = Some(m[1].to_owned());
                continue;
            }
            page.push_str(line.trim_end());
            page.push('\n');
            if malformed.is_match(line)
                || line.starts_with("<<<<<<< ")
                || line.starts_with(">>>>>>> ")
            {
                errors.push(format!("{at}: malformed heading or conflict marker"));
            }
            if let Some(m) = heading.captures(line) {
                let title = label.replace_all(&m[1], "$1").to_lowercase();
                let slug = punctuation.replace_all(title.trim(), "").replace(' ', "-");
                let mut anchor = slug.clone();
                let mut i = 0;
                while !anchors.insert(anchor.clone()) {
                    i += 1;
                    anchor = format!("{slug}-{i}");
                }
            }
            let line = code.replace_all(line, "");
            if unfinished.is_match(&line) || line.contains("]()") {
                errors.push(format!("{at}: invalid link"));
            }
            for m in link.captures_iter(&line) {
                if external.is_match(&m[1]) {
                    continue;
                }
                let (part, fragment) = m[1].split_once('#').unwrap_or((&m[1], ""));
                let part = decode(part.split('?').next().unwrap());
                let target = if part.is_empty() {
                    path.clone()
                } else {
                    path.parent().unwrap().join(part)
                };
                links.push((at.clone(), target, decode(fragment)));
            }
        }
        if block.is_some() || anchors.is_empty() {
            errors.push(format!(
                "{}: unclosed fence or missing heading",
                path.display()
            ));
        }
        pages.insert(path.canonicalize()?, anchors);
    }
    for (at, target, fragment) in &links {
        match target.canonicalize() {
            Ok(p) if p.starts_with(&root) => {
                if !fragment.is_empty() && pages.get(&p).is_some_and(|a| !a.contains(fragment)) {
                    errors.push(format!("{at}: missing {}#{fragment}", target.display()));
                }
            }
            _ => errors.push(format!(
                "{at}: missing or external path {}",
                target.display()
            )),
        }
    }
    let entry = fs::read_to_string(root.join("AGENTS.md"))?;
    let mut sections = entry.split("\n## ").skip(1);
    for (i, tier) in TIERS.iter().enumerate() {
        let sec = sections.next().unwrap_or_default();
        if !sec.starts_with(&format!("{}. ", i + 1))
            || !sec
                .lines()
                .next()
                .unwrap_or_default()
                .contains(&format!("({})", tier.split_whitespace().count()))
        {
            errors.push(format!("invalid tier {}", i + 1));
        }
        for name in tier.split_whitespace() {
            let prefix = if name.contains('/') { "docs/" } else { "" };
            let route = format!("{prefix}{name}.md");
            if !pages.contains_key(&root.join(&route))
                || (name != "AGENTS" && !sec.contains(&format!("]({route})")))
            {
                errors.push(format!("missing AGENTS route to {route}"));
            }
        }
    }
    for (page, ids) in [
        (
            "agent/RULES",
            "project-wide-guidelines documentation-after-merge",
        ),
        (
            "agent/WORKFLOW",
            "update-matrix architecture-consistency-review pr-handoff definition-of-done",
        ),
        ("development/PROGRESS", "current-state--next-action"),
        ("development/TASKS", "open-and-pending completed"),
    ] {
        for id in ids.split_whitespace() {
            if !pages
                .get(&root.join(format!("docs/{page}.md")))
                .is_some_and(|a| a.contains(id))
            {
                errors.push(format!("missing {page}#{id}"));
            }
        }
    }
    let progress = fs::read_to_string(root.join("docs/development/PROGRESS.md"))?;
    let state = progress.split("\n## ").nth(1).unwrap_or_default();
    for field in [
        "Main SHA",
        "Release",
        "CI",
        "Completed",
        "Missing checks",
        "Blockers",
        "Next action",
    ] {
        if !state.contains(&format!("**{field}**")) {
            errors.push(format!("missing progress field {field}"));
        }
    }
    if let Some(m) = Regex::new(r"\*\*Main SHA\*\*.*?`([a-f0-9]{40})`")?.captures(state) {
        if !state.contains(&format!("/compare/{}...main", &m[1])) {
            errors.push("comparison SHA mismatch".into());
        }
        consistency::check(&root, &content, &m[1], reference.is_some(), &mut errors)?;
        if let Some(r) = reference {
            freshness(&m[1], r)?;
        }
    } else {
        errors.push("missing main SHA".into());
    }
    println!(
        "{} documents, {} local references, {} errors",
        paths.len(),
        links.len(),
        errors.len()
    );
    ensure!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_routes_and_links() {
        check(None).unwrap();
    }

    #[test]
    fn rejects_broken_local_links_and_structure() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        fs::write(root.join("AGENTS.md"), "# Guide\n").unwrap();
        fs::create_dir(root.join("docs/development")).unwrap();
        fs::write(root.join("docs/development/PROGRESS.md"), "# Progress\n").unwrap();
        fs::write(
            root.join("README.md"),
            "# Example\n[broken](#missing)\n[escape](../outside)\n##NoSpace\n",
        )
        .unwrap();
        let message = check_root(root, None).unwrap_err().to_string();
        for detail in [
            "#missing",
            "external path",
            "malformed heading",
            "invalid tier",
            "missing progress field",
        ] {
            assert!(message.contains(detail), "{message}");
        }
    }
}
