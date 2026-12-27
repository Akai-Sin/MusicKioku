use super::*;

fn current() -> Pages {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = vec![root.join(EN)];
    for dir in ["docs", ".agents/skills"] {
        collect(&root.join(dir), &mut files).unwrap();
    }
    files
        .into_iter()
        .map(|file| {
            let name = file
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (
                name,
                fs::read_to_string(file).unwrap().replace("\r\n", "\n"),
            )
        })
        .collect()
}

#[test]
fn rejects_inconsistent_transfer_claims_even_with_valid_links() {
    let pages = current();
    for (path, from, to) in [
        (EN, " MiB per track", "0 MiB per track"),
        (VI, " luồng", "0 luồng"),
        (VI, "mọi định dạng", "riêng Hi-Res"),
        (EN, "Downloads continue", "Downloads stop"),
        (AUDIO, " MiB of compressed", "0 MiB of compressed"),
        (AUDIO, "rejects transfers", "accepts transfers"),
        (BEHAVIOR, "one upcoming track", "two upcoming tracks"),
        (
            REQUIREMENTS,
            "Keep filling during pause",
            "Stop during pause",
        ),
        (BEHAVIOR, "continues filling", "stops filling"),
        (
            "docs/architecture/DECISIONS.md",
            "Full Buffer across formats",
            "Full Buffer for Hi-Res only",
        ),
    ] {
        let mut changed = pages.clone();
        changed.insert(path.into(), pages[path].replace(from, to));
        let policy = section(&changed[AUDIO], "Transfer policy").unwrap();
        let error = transfer(&changed, policy).unwrap_err();
        assert!(format!("{error:#}").contains(path), "{path}: {error:#}");
    }
}

#[test]
fn rejects_stale_source_limits_and_bundle_pins() {
    // The fixtures are independent of a pending code change. The full
    // repository check handles synchronization with actual constants.
    let policy = "64 KiB first, 256 KiB subsequent, 6 workers per stream, 256 MiB per track, 10 seconds of contiguous data, coalesced requests up to 1 MiB";
    let source = "const FIRST: u64 = 64 * 1024;
            const BLOCK: u64 = 256 * 1024;
            const WORKERS: usize = 6;
            const FULL_BUFFER_MAX: u64 = 256 * 1024 * 1024;
            const RESERVE: Duration = Duration::from_secs(10);
            const HIRES_RANGE_BATCH: usize = 4;";
    stream(policy, source).unwrap();
    for (from, to) in [
        ("6 workers", "4 workers"),
        ("64 KiB", "32 KiB"),
        ("10 seconds", "9 seconds"),
        ("1 MiB", "2 MiB"),
        ("256 MiB", "40 MiB"),
        ("256 KiB", "128 KiB"),
    ] {
        assert!(stream(&policy.replace(from, to), source).is_err(), "{from}");
    }
    let pins =
        r#"{"audio.lossless.flac":{"version":"1.1.1"},"aura.eclipse.tigro":{"version":"2.0.0"}}"#;
    let build = "Lossless FLAC 1.1.1 and Aura Eclipse · Nuvola 2.0.0.";
    bundle(build, pins).unwrap();
    assert!(bundle(&build.replace("1.1.1", "1.1.10"), pins).is_err());
}

#[test]
fn rejects_stale_defaults_and_skill_instructions() {
    let pages = current();
    for (path, from) in [
        (VI, "đứng đầu"),
        (BEHAVIOR, "Missing artwork restores gray"),
        (INDEX, "Use for documentation updates"),
        (
            ".agents/skills/musickioku-docs/SKILL.md",
            "name: musickioku-docs",
        ),
        (".agents/skills/musickioku-docs/SKILL.md", "## Proof"),
    ] {
        let mut changed = pages.clone();
        changed.insert(path.into(), pages[path].replace(from, "obsolete"));
        assert!(
            defaults(&changed).and_then(|_| skills(&changed)).is_err(),
            "{path}: {from}"
        );
    }
    assert!(section("# Guide\n## Never\n\n## Proof\nProof\n", "Never").is_err());
    assert!(section("# Guide\n## Proof\nA\n## Proof\nB\n", "Proof").is_err());
}

#[test]
fn history_does_not_define_current_policy() {
    let mut pages = current();
    pages.insert(
        "docs/STATUS.md".into(),
        "Full Buffer used 40 MiB and 4 workers".into(),
    );
    transfer(&pages, section(&pages[AUDIO], "Transfer policy").unwrap()).unwrap();
    let areas = review_areas("src/backend.rs\nsrc/ui/shell.rs\ninstaller_win/src/main.rs");
    for topic in ["AUDIO_ENGINE", "EXTENSIONS", "UI_UX", "RELEASE"] {
        assert!(areas.iter().any(|area| area.contains(topic)));
    }
    assert!(!review_areas("new-component/data.rs").is_empty());
    assert!(documentation(".agents/skills/musickioku-docs/SKILL.md"));
    assert!(!documentation(".agents/skills/musickioku-docs/script.rs"));
}
