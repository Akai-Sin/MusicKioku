use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Cursor, Read},
    path::Path,
};
use zip::ZipArchive;

const CHECKSUMS: &str = "SHA256SUMS.txt";
pub const ASSETS: [&str; 12] = [
    "MusicKioku-Setup.exe",
    "MusicKioku-Portable.zip",
    "MusicKioku-Source.zip",
    "MusicKioku_amd64.deb",
    "MusicKioku_arm64.deb",
    "MusicKioku-Portable-linux-x86_64.tar.gz",
    "MusicKioku-Portable-linux-aarch64.tar.gz",
    "MusicKioku-macos-arm64.app.zip",
    "MusicKioku-macos-arm64.dmg",
    "MusicKioku-macos-x86_64.app.zip",
    "MusicKioku-macos-x86_64.dmg",
    CHECKSUMS,
];
pub type Hashes = BTreeMap<String, String>;

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hash_file(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
fn pe(data: &[u8]) -> Result<()> {
    ensure!(
        data.len() >= 64 && data.starts_with(b"MZ"),
        "invalid DOS header"
    );
    let offset = u32::from_le_bytes(data[60..64].try_into()?) as usize;
    ensure!(
        data.get(offset..)
            .is_some_and(|s| s.starts_with(b"PE\0\0\x64\x86")),
        "expected x64 PE"
    );
    Ok(())
}
fn checksums(root: &Path, expected: &[&str]) -> Result<Hashes> {
    let mut hashes = Hashes::new();
    for line in fs::read_to_string(root.join(CHECKSUMS))?.lines() {
        let (sum, name) = line.split_once("  ").context("invalid checksum line")?;
        ensure!(
            expected.contains(&name) && !hashes.contains_key(name),
            "unexpected or duplicate entry {name}"
        );
        ensure!(
            sum == hash_file(&root.join(name))?,
            "checksum mismatch: {name}"
        );
        hashes.insert(name.to_owned(), format!("sha256:{sum}"));
    }
    ensure!(hashes.len() == expected.len(), "incomplete checksums");
    Ok(hashes)
}

pub fn release(root: &Path, sha: &str) -> Result<Hashes> {
    ensure!(
        fs::read_dir(root)?.count() == ASSETS.len() + 1,
        "unexpected artifact contents"
    );
    for name in ASSETS.into_iter().chain(["BUILD.txt"]) {
        ensure!(
            root.join(name).symlink_metadata()?.is_file(),
            "invalid artifact {name}"
        );
    }
    let build = fs::read_to_string(root.join("BUILD.txt"))?;
    let origin = "Windows x64 release build from b1cb9be01f50bb139c7704c2fc96e51a1b0b046b";
    let reused = build.lines().last() == Some(origin);
    ensure!(
        build.lines().eq([
            format!("MusicKioku commit: {sha}"),
            "Bundled extensions commit: c349ad06f6fbdfb402e5714dcc324d4505924387".into(),
            if reused {
                origin
            } else {
                "Windows x64 release build"
            }
            .into()
        ]),
        "build provenance mismatch"
    );
    let mut sums = checksums(root, &ASSETS[..ASSETS.len() - 1])?;
    if reused {
        ensure!(
            sums[ASSETS[0]]
                == "sha256:36eeb7489cee7c6c8ba6a0fdd50c41c97465542d7db40f21684b7213ebf7cff0"
                && sums[ASSETS[1]]
                    == "sha256:185cd2fc184c96c76c1620fa022ec0f96917e95dcf169d6bc445c552ed14d8cd",
            "unexpected reused Windows binaries"
        );
    }
    sums.insert(
        CHECKSUMS.into(),
        format!("sha256:{}", hash_file(&root.join(CHECKSUMS))?),
    );
    pe(&fs::read(root.join(ASSETS[0]))?)?;
    for name in &ASSETS[1..3] {
        let mut zip = ZipArchive::new(fs::File::open(root.join(name))?)?;
        if *name == ASSETS[2] {
            ensure!(zip.comment() == sha.as_bytes(), "source revision mismatch");
        }
        for i in 0..zip.len() {
            let mut f = zip.by_index(i)?;
            ensure!(
                f.name()?.rsplit(['/', '\\']).next() != Some("BUILD.txt"),
                "leaked build metadata"
            );
            io::copy(&mut f, &mut io::sink())?;
        }
    }
    Ok(sums)
}

fn files(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    let mut files = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name()?.replace('\\', "/");
        if name.ends_with('/') {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        ensure!(files.insert(name, data).is_none(), "duplicate ZIP entry");
    }
    Ok(files)
}

pub fn preview(root: &Path, payload: &Path) -> Result<()> {
    let mut expected = vec![ASSETS[0], ASSETS[1], "BUILD.txt"];
    if root.join(ASSETS[2]).exists() {
        expected.push(ASSETS[2]);
    }
    checksums(root, &expected)?;
    let mut portable = files(&fs::read(root.join(ASSETS[1]))?)?;
    pe(portable
        .get("MusicKioku.exe")
        .context("missing portable program")?)?;
    let installer = fs::read(root.join(ASSETS[0]))?;
    pe(&installer)?;
    let embedded = fs::read(payload)?;
    ensure!(
        !embedded.is_empty() && installer.windows(embedded.len()).any(|w| w == embedded),
        "installer lacks staged ZIP"
    );
    let actual: Hashes = portable
        .iter()
        .filter_map(|(name, data)| {
            name.strip_prefix("data/extensions/")
                .map(|n| (n.to_string(), digest(data)))
        })
        .collect();
    ensure!(
        actual == crate::bundle::hashes()?,
        "extension files differ from baseline"
    );
    portable
        .remove("portable.txt")
        .context("missing portable marker")?;
    let mapped = portable
        .into_iter()
        .map(|(k, v)| (k.replacen("data/extensions/", "starter_extensions/", 1), v))
        .collect::<BTreeMap<_, _>>();
    ensure!(
        files(&embedded)? == mapped,
        "installer payload differs from Portable"
    );
    println!(
        "Matched {} embedded files against the portable build",
        mapped.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
    fn archive(path: &Path, name: &str, comment: &str) {
        let mut z = ZipWriter::new(fs::File::create(path).unwrap());
        z.set_comment(comment).unwrap();
        z.start_file(name, SimpleFileOptions::default()).unwrap();
        z.write_all(b"test").unwrap();
        z.finish().unwrap();
    }
    fn sums(root: &Path) {
        let mut s = String::new();
        for name in &ASSETS[..ASSETS.len() - 1] {
            s.push_str(&format!(
                "{}  {name}\r\n",
                hash_file(&root.join(name)).unwrap()
            ));
        }
        fs::write(root.join(CHECKSUMS), s).unwrap();
    }
    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut exe = [0u8; 70];
        exe[..2].copy_from_slice(b"MZ");
        exe[60] = 64;
        exe[64..].copy_from_slice(b"PE\0\0\x64\x86");
        fs::write(root.join(ASSETS[0]), exe).unwrap();
        archive(&root.join(ASSETS[1]), "MusicKioku.exe", "");
        archive(&root.join(ASSETS[2]), "src/main.rs", SHA);
        fs::write(root.join("BUILD.txt"),format!("MusicKioku commit: {SHA}\r\nBundled extensions commit: c349ad06f6fbdfb402e5714dcc324d4505924387\r\nWindows x64 release build\r\n")).unwrap();
        for name in &ASSETS[3..ASSETS.len() - 1] {
            fs::write(root.join(name), name).unwrap();
        }
        sums(root);
        dir
    }
    #[test]
    fn rejects_incomplete_or_changed_native_packages() {
        let d = fixture();
        let file = d.path().join(ASSETS[3]);
        fs::write(&file, "changed").unwrap();
        assert!(release(d.path(), SHA).is_err());
        fs::remove_file(file).unwrap();
        assert!(release(d.path(), SHA).is_err());
    }
    #[test]
    fn checks_provenance_paths_and_digests() {
        let d = fixture();
        let root = d.path();
        assert_eq!(release(root, SHA).unwrap().len(), ASSETS.len());
        assert!(release(root, "different").is_err());
        let path = root.join(CHECKSUMS);
        let s = fs::read_to_string(&path).unwrap();
        for invalid in [
            s.repeat(2),
            s.lines().next().unwrap().to_string(),
            s.replace(ASSETS[0], "../evil"),
            s.replace("  ", " "),
        ] {
            fs::write(&path, invalid).unwrap();
            assert!(release(root, SHA).is_err());
        }
        sums(root);
        fs::write(root.join(ASSETS[0]), b"damaged").unwrap();
        assert!(release(root, SHA).is_err());
        sums(root);
        assert!(release(root, SHA).is_err());
    }
    #[test]
    fn rejects_wrong_revision_and_leaked_metadata() {
        let d = fixture();
        let root = d.path();
        for (name, comment) in [
            ("src/lib.rs", "other"),
            ("sub/BUILD.txt", SHA),
            ("sub\\BUILD.txt", SHA),
        ] {
            archive(&root.join(ASSETS[2]), name, comment);
            sums(root);
            assert!(release(root, SHA).is_err());
        }
    }
    #[test]
    fn empty_and_multichunk_hashing() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("input");
        for n in [0, 2097167] {
            let b = vec![17; n];
            fs::write(&p, &b).unwrap();
            assert_eq!(hash_file(&p).unwrap(), digest(&b));
        }
    }
}
