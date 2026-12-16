//! Shared by the Windows installer and desktop application.
use std::path::PathBuf;

pub const NAME: &str = "MusicKioku";

pub fn data_dir() -> Option<PathBuf> {
    let base = directories::BaseDirs::new()?;
    let parent = base.data_dir();
    let root = parent.join(NAME);
    // Preserve profiles on case-sensitive volumes if the installer couldn't rename them.
    let legacy = parent.join("musickioku");
    if !root.exists() && legacy.is_dir() {
        return Some(legacy.join("data"));
    }
    Some(root.join("data"))
}
