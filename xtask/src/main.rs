mod bundle;
mod docs;
mod publish;
mod verify;

use anyhow::{Context, Result, bail, ensure};
use std::{env, path::Path, process::Command};

fn run(program: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("start {program}"))?;
    ensure!(
        out.status.success(),
        "{program} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    match args.as_slice() {
        ["check-docs"] => docs::check(None),
        ["check-docs", "--main", r] => docs::check(Some(r)),
        ["package-extensions", rest @ ..] => {
            let windows = rest.first() == Some(&"--windows");
            let [src, dst @ ..] = &rest[usize::from(windows)..] else {
                bail!("missing extension source")
            };
            ensure!(!dst.is_empty(), "missing destination");
            bundle::stage(Path::new(src), dst, windows)
        }
        ["verify-preview", root, payload] => verify::preview(Path::new(root), Path::new(payload)),
        ["verify-release", root, sha] => verify::release(Path::new(root), sha).map(|_| ()),
        ["publish-release", root] => publish::dispatch(Path::new(root)),
        ["version"] => {
            let data: serde_json::Value = serde_json::from_str(&run(
                "cargo",
                &["metadata", "--no-deps", "--format-version=1", "--locked"],
            )?)?;
            println!(
                "{}",
                data["packages"][0]["version"]
                    .as_str()
                    .context("missing version")?
            );
            Ok(())
        }
        _ => bail!(
            "usage: cargo xtask check-docs [--main REF] | package-extensions [--windows] SOURCE DEST... | verify-preview DIR PAYLOAD | verify-release DIR SHA | publish-release DIR | version"
        ),
    }
}
