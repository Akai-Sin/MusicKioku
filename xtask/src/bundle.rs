use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeMap, fs, io::Write, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Defaults {
    #[serde(rename = "audio.lossless.flac")]
    flac: Spec,
    #[serde(rename = "aura.eclipse.tigro")]
    aura: Spec,
}
#[derive(Deserialize)]
struct Spec {
    version: String,
    files: Files,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Files {
    #[serde(rename = "manifest.json")]
    manifest: String,
    #[serde(rename = "main.js")]
    script: String,
}
fn defaults() -> Result<[(&'static str, Spec); 2]> {
    let spec: Defaults =
        serde_json::from_str(include_str!("../../scripts/default-extensions.json"))?;
    Ok([
        ("audio.lossless.flac", spec.flac),
        ("aura.eclipse.tigro", spec.aura),
    ])
}

pub fn hashes() -> Result<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for (id, s) in defaults()? {
        hashes.insert(format!("{id}/manifest.json"), s.files.manifest);
        hashes.insert(format!("{id}/main.js"), s.files.script);
    }
    Ok(hashes)
}

pub fn stage(source: &Path, destinations: &[&str], windows: bool) -> Result<()> {
    let mut payload = BTreeMap::new();
    let mut seed = vec![];
    for (id, s) in defaults()? {
        let dir = source.join(id);
        ensure!(
            !dir.is_symlink() && fs::read_dir(&dir)?.count() == 2,
            "unexpected contents of {id}"
        );
        for (name, hash) in [
            ("manifest.json", s.files.manifest),
            ("main.js", s.files.script),
        ] {
            let path = dir.join(name);
            ensure!(path.symlink_metadata()?.is_file(), "invalid {id}/{name}");
            let data = fs::read(&path)?;
            if name == "manifest.json" {
                let m: serde_json::Value = serde_json::from_slice(&data)?;
                ensure!(
                    m["id"] == id && m["version"] == s.version,
                    "manifest mismatch for {id}"
                );
            }
            // Compare Unix checkouts to the CRLF reference without modifying staged bytes.
            let normalized;
            let bytes = if windows {
                &data[..]
            } else {
                normalized = std::str::from_utf8(&data)?.replace('\n', "\r\n");
                normalized.as_bytes()
            };
            ensure!(
                crate::verify::digest(bytes) == hash,
                "SHA-256 mismatch for {id}/{name}"
            );
            payload.insert(format!("{id}/{name}"), data);
        }
        seed.push(serde_json::json!({"id":id,"enabled":true,"settings":{}}));
    }
    if !windows {
        payload.insert(
            "extensions.json".into(),
            format!("{}\n", serde_json::to_string(&seed)?).into_bytes(),
        );
    }
    for dest in destinations {
        let root = Path::new(dest);
        fs::create_dir_all(root)?;
        ensure!(
            !root.is_symlink() && fs::read_dir(root)?.next().is_none(),
            "expected empty staging directory: {dest}"
        );
        for (name, data) in &payload {
            let target = root.join(name);
            fs::create_dir_all(target.parent().unwrap())?;
            fs::File::create_new(&target)?.write_all(data)?;
            ensure!(fs::read(target)? == *data, "staged bytes differ for {name}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseline_rejects_unknown_or_duplicate_keys() {
        let s = include_str!("../../scripts/default-extensions.json");
        for bad in [
            s.replace("audio.lossless.flac", "other"),
            s.replace("aura.eclipse.tigro", "audio.lossless.flac"),
            s.replace("main.js", "manifest.json"),
        ] {
            assert!(serde_json::from_str::<Defaults>(&bad).is_err());
        }
        assert_eq!(hashes().unwrap().len(), 4);
    }
    #[test]
    fn missing_sources_never_write_a_partial_package() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("out");
        assert!(stage(d.path(), &[target.to_str().unwrap()], true).is_err());
        assert!(!target.exists());
    }
}
