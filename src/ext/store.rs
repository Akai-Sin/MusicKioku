//! Repository-backed Extension Store for GitHub, GitLab, Codeberg, Gitea, and direct
//! extension catalogs / `.zip` manifests.

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ExtManifest;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepoKind {
    GitHub,
    GitLab,
    Codeberg,
    Direct,
}

impl RepoKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Codeberg => "Codeberg",
            Self::Direct => "URL",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepoSource {
    GitHub {
        owner: String,
        repo: String,
        branch: Option<String>,
        subpath: Option<String>,
    },
    GitLab {
        host: String,
        project_path: String,
        branch: Option<String>,
        subpath: Option<String>,
    },
    Codeberg {
        host: String,
        owner: String,
        repo: String,
        branch: Option<String>,
        subpath: Option<String>,
    },
    DirectZip(String),
    DirectJson(String),
}

impl RepoSource {
    pub fn kind(&self) -> RepoKind {
        match self {
            Self::GitHub { .. } => RepoKind::GitHub,
            Self::GitLab { .. } => RepoKind::GitLab,
            Self::Codeberg { .. } => RepoKind::Codeberg,
            Self::DirectZip(_) | Self::DirectJson(_) => RepoKind::Direct,
        }
    }

    pub fn canonical_url(&self) -> String {
        match self {
            Self::GitHub { owner, repo, branch: Some(b), .. } => format!("https://github.com/{owner}/{repo}/tree/{b}"),
            Self::GitHub { owner, repo, branch: None, .. } => format!("https://github.com/{owner}/{repo}"),
            Self::GitLab { host, project_path, branch: Some(b), .. } => format!("https://{host}/{project_path}/-/tree/{b}"),
            Self::GitLab { host, project_path, branch: None, .. } => format!("https://{host}/{project_path}"),
            Self::Codeberg { host, owner, repo, branch: Some(b), .. } => format!("https://{host}/{owner}/{repo}/src/branch/{b}"),
            Self::Codeberg { host, owner, repo, branch: None, .. } => format!("https://{host}/{owner}/{repo}"),
            Self::DirectZip(u) | Self::DirectJson(u) => u.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum StoreDownload {
    Zip {
        url: String,
        sub_hint: Option<String>,
    },
    RawFiles {
        files: Vec<(String, String)>, // (relative path, download URL)
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoreEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub repo_kind: RepoKind,
    pub repo_url: String,
    pub provides: Vec<String>,
    pub download: StoreDownload,
}

pub const BUILTIN_STORE_REPO: &str = "https://github.com/vtungo7/ytm-rs-extensions";
const BUILTIN_STORE_JSON: &str = include_str!("builtin_store.json");

pub(super) fn is_default_extension(id: &str) -> bool {
    static DEFAULTS: std::sync::LazyLock<serde_json::Map<String, Value>> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../scripts/default-extensions.json"))
            .expect("invalid bundled extension allowlist")
    });
    DEFAULTS.contains_key(id)
}

pub fn is_builtin_repo(url: &str) -> bool {
    let norm = |s: &str| {
        s.trim()
            .trim_end_matches('/')
            .trim_end_matches(".git")
            .to_ascii_lowercase()
    };
    let n = norm(url);
    n == norm(BUILTIN_STORE_REPO) || n == "vtungo7/ytm-rs-extensions"
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedStoreRepo {
    pub url: String,
    pub label: String,
    pub host_kind: RepoKind,
    pub entry_count: usize,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct StoreDiskState {
    repos: Vec<SavedStoreRepo>,
    cached_entries: Vec<StoreEntry>,
}

pub fn builtin_catalog() -> Vec<StoreEntry> {
    serde_json::from_str::<Value>(BUILTIN_STORE_JSON)
        .ok()
        .and_then(|v| parse_store_index_value(&v, RepoKind::GitHub, BUILTIN_STORE_REPO).ok())
        .unwrap_or_default()
}

// Apply the packaged allowlist only to the hidden repository. Keep custom IDs and
// metadata intact, including custom entries with IDs absent from the default set.
fn filter_builtin_entries(entries: &mut Vec<StoreEntry>) -> usize {
    let mut seen = HashSet::new();
    entries.retain(|entry| {
        !is_builtin_repo(&entry.repo_url) || (is_default_extension(&entry.id) && seen.insert(entry.id.clone()))
    });
    seen.len()
}

/// Ensures the built-in hidden Store repository and its offline fallback catalog are present.
pub fn ensure_builtin_catalog(repos: &mut Vec<SavedStoreRepo>, entries: &mut Vec<StoreEntry>) -> bool {
    let previous_len = entries.len();
    let mut count = filter_builtin_entries(entries);
    let mut changed = entries.len() != previous_len;
    for item in builtin_catalog() {
        if !entries.iter().any(|e| e.id == item.id) {
            entries.push(item);
            count += 1;
            changed = true;
        }
    }

    if let Some(existing) = repos.iter_mut().find(|r| is_builtin_repo(&r.url)) {
        if !existing.hidden {
            existing.hidden = true;
            changed = true;
        }
        if existing.entry_count != count {
            existing.entry_count = count;
            changed = true;
        }
    } else {
        repos.insert(
            0,
            SavedStoreRepo {
                url: BUILTIN_STORE_REPO.to_owned(),
                label: "Built-in Lossless Store".to_owned(),
                host_kind: RepoKind::GitHub,
                entry_count: count,
                hidden: true,
            },
        );
        changed = true;
    }

    changed
}

pub fn load_store_state(path: &Path) -> (Vec<SavedStoreRepo>, Vec<StoreEntry>) {
    let (mut repos, mut entries) = std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<StoreDiskState>(&raw).ok())
        .map(|s| (s.repos, s.cached_entries))
        .unwrap_or_default();
    if ensure_builtin_catalog(&mut repos, &mut entries) && path.parent().is_some_and(Path::exists) {
        save_store_state(path, &repos, &entries);
    }
    (repos, entries)
}

pub fn save_store_state(path: &Path, repos: &[SavedStoreRepo], entries: &[StoreEntry]) {
    let mut state = StoreDiskState {
        repos: repos.to_vec(),
        cached_entries: entries.to_vec(),
    };
    let count = filter_builtin_entries(&mut state.cached_entries);
    for repo in state.repos.iter_mut().filter(|r| is_builtin_repo(&r.url)) {
        repo.entry_count = count;
    }
    if let Ok(json) = serde_json::to_string_pretty(&state) {
        let _ = std::fs::write(path, json);
    }
}

/// Parses GitHub, GitLab, Codeberg/Gitea/Forgejo links, `owner/repo` shorthands, or direct
/// `.json` / `.zip` URLs cleanly.
pub fn parse_repo_input(raw: &str) -> Result<RepoSource> {
    let trimmed = raw.trim().trim_end_matches('/');
    ensure!(!trimmed.is_empty(), "repository URL cannot be empty");

    // Allow GitHub `owner/repo` shorthand.
    if !trimmed.contains("://") && !trimmed.contains('.') {
        let parts: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() == 2 {
            return Ok(RepoSource::GitHub {
                owner: parts[0].to_owned(),
                repo: parts[1].trim_end_matches(".git").to_owned(),
                branch: None,
                subpath: None,
            });
        }
    }

    let normalized = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = url::Url::parse(&normalized).context("invalid repository URL")?;
    ensure!(
        matches!(parsed.scheme(), "http" | "https"),
        "repository URL must use http or https"
    );
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let path_str = parsed.path().trim_matches('/');

    if path_str.ends_with(".zip") {
        return Ok(RepoSource::DirectZip(normalized));
    }
    if path_str.ends_with(".json") && !host.contains("github.com") && !host.contains("codeberg.org") {
        return Ok(RepoSource::DirectJson(normalized));
    }
    if host == "raw.githubusercontent.com" && path_str.ends_with(".json") {
        return Ok(RepoSource::DirectJson(normalized));
    }

    let segs: Vec<&str> = path_str.split('/').filter(|s| !s.is_empty()).collect();

    if host == "github.com" || host == "www.github.com" {
        ensure!(segs.len() >= 2, "expected https://github.com/<owner>/<repo>");
        let owner = segs[0].to_owned();
        let repo = segs[1].trim_end_matches(".git").to_owned();
        let (branch, subpath) = if segs.get(2) == Some(&"tree") && segs.len() >= 4 {
            let sub = (segs.len() > 4).then(|| segs[4..].join("/"));
            (Some(segs[3].to_owned()), sub)
        } else {
            (None, None)
        };
        return Ok(RepoSource::GitHub { owner, repo, branch, subpath });
    }

    if host == "codeberg.org" || host.contains("gitea") || host.contains("forgejo") {
        ensure!(segs.len() >= 2, "expected https://{host}/<owner>/<repo>");
        let owner = segs[0].to_owned();
        let repo = segs[1].trim_end_matches(".git").to_owned();
        let (branch, subpath) = if segs.get(2) == Some(&"src") && segs.get(3) == Some(&"branch") && segs.len() >= 5 {
            let sub = (segs.len() > 5).then(|| segs[5..].join("/"));
            (Some(segs[4].to_owned()), sub)
        } else {
            (None, None)
        };
        return Ok(RepoSource::Codeberg { host, owner, repo, branch, subpath });
    }

    if host.contains("gitlab") {
        ensure!(segs.len() >= 2, "expected https://{host}/<group>/<repo>");
        if let Some(marker) = segs.iter().position(|&s| s == "-") {
            let proj = segs[..marker].join("/").trim_end_matches(".git").to_owned();
            let (branch, subpath) = if segs.get(marker + 1) == Some(&"tree") && segs.len() > marker + 2 {
                let sub = (segs.len() > marker + 3).then(|| segs[marker + 3..].join("/"));
                (Some(segs[marker + 2].to_owned()), sub)
            } else {
                (None, None)
            };
            return Ok(RepoSource::GitLab {
                host,
                project_path: proj,
                branch,
                subpath,
            });
        }
        return Ok(RepoSource::GitLab {
            host,
            project_path: segs.join("/").trim_end_matches(".git").to_owned(),
            branch: None,
            subpath: None,
        });
    }

    if path_str.ends_with(".json") {
        return Ok(RepoSource::DirectJson(normalized));
    }

    // Unknown Forgejo/Gitea/custom git host with `/owner/repo` layout -> try Gitea/Forgejo style first.
    if segs.len() >= 2 {
        return Ok(RepoSource::Codeberg {
            host,
            owner: segs[0].to_owned(),
            repo: segs[1].trim_end_matches(".git").to_owned(),
            branch: None,
            subpath: None,
        });
    }

    Ok(RepoSource::DirectJson(normalized))
}

pub async fn fetch_repo_catalog(http: &reqwest::Client, source: &RepoSource) -> Result<Vec<StoreEntry>> {
    match source {
        RepoSource::DirectZip(url) => fetch_direct_zip_entry(http, url).await.map(|e| vec![e]),
        RepoSource::DirectJson(url) => fetch_direct_json_entries(http, url).await,
        RepoSource::GitHub { owner, repo, branch, subpath } => {
            let mut entries = fetch_github_catalog(http, owner, repo, branch.as_deref(), subpath.as_deref()).await?;
            if is_builtin_repo(&source.canonical_url()) {
                // Also covers the manifest, tree scan and release fallback paths.
                filter_builtin_entries(&mut entries);
            }
            Ok(entries)
        }
        RepoSource::Codeberg { host, owner, repo, branch, subpath } => {
            fetch_codeberg_catalog(http, host, owner, repo, branch.as_deref(), subpath.as_deref()).await
        }
        RepoSource::GitLab { host, project_path, branch, subpath } => {
            fetch_gitlab_catalog(http, host, project_path, branch.as_deref(), subpath.as_deref()).await
        }
    }
}

async fn http_text(http: &reqwest::Client, url: &str) -> Result<String> {
    let text = http
        .get(url)
        .header("User-Agent", "MusicKioku-extension-store")
        .header("Accept", "application/json, text/plain, */*")
        .timeout(Duration::from_secs(12))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(text)
}

async fn http_json(http: &reqwest::Client, url: &str) -> Result<Value> {
    let val = http
        .get(url)
        .header("User-Agent", "MusicKioku-extension-store")
        .header("Accept", "application/vnd.github+json, application/json")
        .timeout(Duration::from_secs(12))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(val)
}

async fn fetch_direct_zip_entry(http: &reqwest::Client, zip_url: &str) -> Result<StoreEntry> {
    let bytes = http
        .get(zip_url)
        .header("User-Agent", "MusicKioku-extension-store")
        .timeout(Duration::from_secs(20))
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let manifest = read_manifest_from_zip_bytes(&bytes, None)?;
    Ok(entry_from_manifest(
        &manifest,
        RepoKind::Direct,
        zip_url,
        StoreDownload::Zip {
            url: zip_url.to_owned(),
            sub_hint: None,
        },
    ))
}

async fn fetch_direct_json_entries(http: &reqwest::Client, json_url: &str) -> Result<Vec<StoreEntry>> {
    let txt = http_text(http, json_url).await?;
    let val: Value = serde_json::from_str(&txt).context("invalid store/manifest JSON")?;
    if val.get("id").is_some() && val.get("name").is_some() {
        let m: ExtManifest = serde_json::from_value(val)?;
        let base = json_url.rsplit_once('/').map(|(b, _)| b).unwrap_or(json_url);
        let main_url = format!("{base}/{}", m.main);
        let files = vec![
            ("manifest.json".to_owned(), json_url.to_owned()),
            (m.main.clone(), main_url),
        ];
        return Ok(vec![entry_from_manifest(
            &m,
            RepoKind::Direct,
            json_url,
            StoreDownload::RawFiles { files },
        )]);
    }
    parse_store_index_value(&val, RepoKind::Direct, json_url)
}

async fn fetch_github_index(http: &reqwest::Client, url: &str, repo_url: &str) -> Result<Vec<StoreEntry>> {
    let val = serde_json::from_str(&http_text(http, url).await?)?;
    parse_store_index_value(&val, RepoKind::GitHub, repo_url)
}

async fn fetch_github_catalog(
    http: &reqwest::Client,
    owner: &str,
    repo: &str,
    explicit_branch: Option<&str>,
    subpath: Option<&str>,
) -> Result<Vec<StoreEntry>> {
    let mut repo_url = format!("https://github.com/{owner}/{repo}");
    if let Some(branch) = explicit_branch
        && is_builtin_repo(&repo_url)
    {
        // An explicitly added branch is a separate, user-managed Store.
        repo_url.push_str(&format!("/tree/{branch}"));
    }
    let meta = http_json(http, &format!("https://api.github.com/repos/{owner}/{repo}")).await.ok();
    let branch = explicit_branch
        .map(str::to_owned)
        .or_else(|| meta.as_ref().and_then(|v| v["default_branch"].as_str().map(str::to_owned)))
        .unwrap_or_else(|| "main".to_owned());

    let raw_base = format!("https://raw.githubusercontent.com/{owner}/{repo}/{branch}");

    // 1. Check store/registry index JSONs.
    for index_name in ["store.json", "registry.json", "extensions.json"] {
        let idx_url = format!("{raw_base}/{index_name}");
        if let Ok(parsed) = fetch_github_index(http, &idx_url, &repo_url).await
            && !parsed.is_empty()
        {
            return Ok(parsed);
        }
    }

    // 2. Check target manifest (`<subpath>/manifest.json` or root `manifest.json`) + latest release zip.
    let manifest_rel = match subpath {
        Some(sub) if !sub.is_empty() => format!("{sub}/manifest.json"),
        _ => "manifest.json".to_owned(),
    };
    if let Ok(txt) = http_text(http, &format!("{raw_base}/{manifest_rel}")).await
        && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&txt)
    {
        let mut download_url = format!("https://github.com/{owner}/{repo}/archive/refs/heads/{branch}.zip");
        if subpath.is_none()
            && let Ok(rel) = http_json(http, &format!("https://api.github.com/repos/{owner}/{repo}/releases/latest")).await
            && let Some(asset_url) = rel["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .find_map(|a| {
                    let name = a["name"].as_str()?;
                    name.to_ascii_lowercase().ends_with(".zip").then(|| a["browser_download_url"].as_str().map(str::to_owned)).flatten()
                })
        {
            download_url = asset_url;
        }
        return Ok(vec![entry_from_manifest(
            &manifest,
            RepoKind::GitHub,
            &repo_url,
            StoreDownload::Zip {
                url: download_url,
                sub_hint: subpath.map(str::to_owned),
            },
        )]);
    }

    // 3. Scan tree for nested `*/manifest.json` extensions (multi-extension repositories!).
    let tree_url = format!("https://api.github.com/repos/{owner}/{repo}/git/trees/{branch}?recursive=1");
    if let Ok(tree) = http_json(http, &tree_url).await {
        let archive_url = format!("https://github.com/{owner}/{repo}/archive/refs/heads/{branch}.zip");
        let manifest_paths: Vec<String> = tree["tree"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|node| node["path"].as_str().map(str::to_owned))
            .filter(|p| p == "manifest.json" || p.ends_with("/manifest.json"))
            .take(24)
            .collect();

        let mut entries = Vec::new();
        for mp in manifest_paths {
            if let Ok(m_txt) = http_text(http, &format!("{raw_base}/{mp}")).await
                && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&m_txt)
            {
                let sub_hint = mp.strip_suffix("/manifest.json").map(str::to_owned);
                entries.push(entry_from_manifest(
                    &manifest,
                    RepoKind::GitHub,
                    &repo_url,
                    StoreDownload::Zip {
                        url: archive_url.clone(),
                        sub_hint,
                    },
                ));
            }
        }
        if !entries.is_empty() {
            return Ok(entries);
        }
    }

    // 4. Finally check latest release `.zip` assets directly.
    if let Ok(rel) = http_json(http, &format!("https://api.github.com/repos/{owner}/{repo}/releases/latest")).await {
        let mut entries = Vec::new();
        for a in rel["assets"].as_array().into_iter().flatten() {
            if let (Some(name), Some(dl)) = (a["name"].as_str(), a["browser_download_url"].as_str())
                && name.to_ascii_lowercase().ends_with(".zip")
                && let Ok(mut e) = fetch_direct_zip_entry(http, dl).await
            {
                e.repo_kind = RepoKind::GitHub;
                e.repo_url = repo_url.clone();
                entries.push(e);
            }
        }
        if !entries.is_empty() {
            return Ok(entries);
        }
    }

    Err(anyhow!("No extension manifest.json or store index found in {repo_url}"))
}

async fn fetch_codeberg_catalog(
    http: &reqwest::Client,
    host: &str,
    owner: &str,
    repo: &str,
    explicit_branch: Option<&str>,
    subpath: Option<&str>,
) -> Result<Vec<StoreEntry>> {
    let repo_url = format!("https://{host}/{owner}/{repo}");
    let meta = http_json(http, &format!("https://{host}/api/v1/repos/{owner}/{repo}")).await.ok();
    let branch = explicit_branch
        .map(str::to_owned)
        .or_else(|| meta.as_ref().and_then(|v| v["default_branch"].as_str().map(str::to_owned)))
        .unwrap_or_else(|| "main".to_owned());

    let raw_base = format!("https://{host}/{owner}/{repo}/raw/branch/{branch}");
    for index_name in ["store.json", "registry.json", "extensions.json"] {
        if let Ok(txt) = http_text(http, &format!("{raw_base}/{index_name}")).await
            && let Ok(val) = serde_json::from_str::<Value>(&txt)
        {
            let parsed = parse_store_index_value(&val, RepoKind::Codeberg, &repo_url)?;
            if !parsed.is_empty() {
                return Ok(parsed);
            }
        }
    }

    let manifest_rel = match subpath {
        Some(sub) if !sub.is_empty() => format!("{sub}/manifest.json"),
        _ => "manifest.json".to_owned(),
    };
    let archive_url = format!("https://{host}/{owner}/{repo}/archive/{branch}.zip");
    if let Ok(txt) = http_text(http, &format!("{raw_base}/{manifest_rel}")).await
        && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&txt)
    {
        return Ok(vec![entry_from_manifest(
            &manifest,
            RepoKind::Codeberg,
            &repo_url,
            StoreDownload::Zip {
                url: archive_url,
                sub_hint: subpath.map(str::to_owned),
            },
        )]);
    }

    // Tree scan on Forgejo / Gitea API.
    if let Ok(tree) = http_json(http, &format!("https://{host}/api/v1/repos/{owner}/{repo}/git/trees/{branch}?recursive=1")).await {
        let mut entries = Vec::new();
        for mp in tree["tree"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n["path"].as_str())
            .filter(|p| *p == "manifest.json" || p.ends_with("/manifest.json"))
            .take(24)
        {
            if let Ok(m_txt) = http_text(http, &format!("{raw_base}/{mp}")).await
                && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&m_txt)
            {
                let sub_hint = mp.strip_suffix("/manifest.json").map(str::to_owned);
                entries.push(entry_from_manifest(
                    &manifest,
                    RepoKind::Codeberg,
                    &repo_url,
                    StoreDownload::Zip {
                        url: archive_url.clone(),
                        sub_hint,
                    },
                ));
            }
        }
        if !entries.is_empty() {
            return Ok(entries);
        }
    }

    // Gitea/Forgejo releases `.zip` fallback
    if let Ok(Value::Array(releases)) = http_json(http, &format!("https://{host}/api/v1/repos/{owner}/{repo}/releases?limit=3")).await {
        for rel in releases {
            for a in rel["assets"].as_array().into_iter().flatten() {
                if let (Some(name), Some(dl)) = (a["name"].as_str(), a["browser_download_url"].as_str())
                    && name.to_ascii_lowercase().ends_with(".zip")
                    && let Ok(mut e) = fetch_direct_zip_entry(http, dl).await
                {
                    e.repo_kind = RepoKind::Codeberg;
                    e.repo_url = repo_url.clone();
                    return Ok(vec![e]);
                }
            }
        }
    }

    Err(anyhow!("No extension manifest.json or store index found in {repo_url}"))
}

async fn fetch_gitlab_catalog(
    http: &reqwest::Client,
    host: &str,
    project_path: &str,
    explicit_branch: Option<&str>,
    subpath: Option<&str>,
) -> Result<Vec<StoreEntry>> {
    let encoded_proj: String = url::form_urlencoded::byte_serialize(project_path.as_bytes()).collect();
    let repo_url = format!("https://{host}/{project_path}");
    let meta = http_json(http, &format!("https://{host}/api/v4/projects/{encoded_proj}")).await.ok();
    let branch = explicit_branch
        .map(str::to_owned)
        .or_else(|| meta.as_ref().and_then(|v| v["default_branch"].as_str().map(str::to_owned)))
        .unwrap_or_else(|| "main".to_owned());

    let raw_file = |file_path: &str| {
        let enc_f: String = url::form_urlencoded::byte_serialize(file_path.as_bytes()).collect();
        format!("https://{host}/api/v4/projects/{encoded_proj}/repository/files/{enc_f}/raw?ref={branch}")
    };

    for index_name in ["store.json", "registry.json", "extensions.json"] {
        if let Ok(txt) = http_text(http, &raw_file(index_name)).await
            && let Ok(val) = serde_json::from_str::<Value>(&txt)
        {
            let parsed = parse_store_index_value(&val, RepoKind::GitLab, &repo_url)?;
            if !parsed.is_empty() {
                return Ok(parsed);
            }
        }
    }

    let proj_leaf = project_path.rsplit('/').next().unwrap_or(project_path);
    let archive_url = format!("https://{host}/{project_path}/-/archive/{branch}/{proj_leaf}-{branch}.zip");
    let manifest_rel = match subpath {
        Some(sub) if !sub.is_empty() => format!("{sub}/manifest.json"),
        _ => "manifest.json".to_owned(),
    };
    if let Ok(txt) = http_text(http, &raw_file(&manifest_rel)).await
        && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&txt)
    {
        return Ok(vec![entry_from_manifest(
            &manifest,
            RepoKind::GitLab,
            &repo_url,
            StoreDownload::Zip {
                url: archive_url,
                sub_hint: subpath.map(str::to_owned),
            },
        )]);
    }

    if let Ok(Value::Array(tree)) = http_json(
        http,
        &format!("https://{host}/api/v4/projects/{encoded_proj}/repository/tree?recursive=true&ref={branch}&per_page=100"),
    )
    .await
    {
        let mut entries = Vec::new();
        for mp in tree
            .iter()
            .filter_map(|n| n["path"].as_str())
            .filter(|p| *p == "manifest.json" || p.ends_with("/manifest.json"))
            .take(24)
        {
            if let Ok(m_txt) = http_text(http, &raw_file(mp)).await
                && let Ok(manifest) = serde_json::from_str::<ExtManifest>(&m_txt)
            {
                let sub_hint = mp.strip_suffix("/manifest.json").map(str::to_owned);
                entries.push(entry_from_manifest(
                    &manifest,
                    RepoKind::GitLab,
                    &repo_url,
                    StoreDownload::Zip {
                        url: archive_url.clone(),
                        sub_hint,
                    },
                ));
            }
        }
        if !entries.is_empty() {
            return Ok(entries);
        }
    }

    Err(anyhow!("No extension manifest.json or store index found in {repo_url}"))
}

pub fn parse_store_index_value(val: &Value, kind: RepoKind, repo_url: &str) -> Result<Vec<StoreEntry>> {
    let list = if let Some(arr) = val.as_array() {
        arr.clone()
    } else if let Some(arr) = val.get("extensions").and_then(Value::as_array) {
        arr.clone()
    } else if let Some(arr) = val.get("items").and_then(Value::as_array) {
        arr.clone()
    } else {
        return Ok(Vec::new());
    };

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let builtin = is_builtin_repo(repo_url);
    for item in list {
        let Some(id) = item["id"].as_str().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        if (builtin && !is_default_extension(id)) || !seen.insert(id.to_owned()) {
            continue;
        }
        let name = item["name"].as_str().unwrap_or(id).to_owned();
        let version = item["version"].as_str().unwrap_or("1.0.0").to_owned();
        let author = item["author"].as_str().unwrap_or("Community").to_owned();
        let description = item["description"].as_str().unwrap_or_default().to_owned();
        let provides = item["provides"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();

        let dl_url = item["downloadUrl"]
            .as_str()
            .or_else(|| item["zipUrl"].as_str())
            .or_else(|| item["url"].as_str())
            .or_else(|| item["archiveUrl"].as_str());
        let sub_hint = item["path"]
            .as_str()
            .or_else(|| item["subpath"].as_str())
            .map(str::to_owned);
        let download = if let Some(u) = dl_url {
            StoreDownload::Zip {
                url: u.to_owned(),
                sub_hint,
            }
        } else if let Some(files_map) = item["files"].as_object() {
            let files = files_map
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect();
            StoreDownload::RawFiles { files }
        } else {
            continue;
        };

        out.push(StoreEntry {
            id: id.to_owned(),
            name,
            version,
            author,
            description,
            repo_kind: kind.clone(),
            repo_url: repo_url.to_owned(),
            provides,
            download,
        });
    }
    Ok(out)
}

fn entry_from_manifest(
    m: &ExtManifest,
    kind: RepoKind,
    repo_url: &str,
    download: StoreDownload,
) -> StoreEntry {
    let provides = if m.provides.is_empty() {
        m.actions.iter().map(|a| a.name.clone()).collect()
    } else {
        m.provides.clone()
    };
    StoreEntry {
        id: m.id.clone(),
        name: m.name.clone(),
        version: m.version.clone(),
        author: m.author.clone(),
        description: m.description.clone(),
        repo_kind: kind,
        repo_url: repo_url.to_owned(),
        provides,
        download,
    }
}

fn read_manifest_from_zip_bytes(bytes: &[u8], sub_hint: Option<&str>) -> Result<ExtManifest> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    let mut best: Option<String> = None;
    let hint_norm = sub_hint.map(|s| s.trim_matches('/').to_owned());
    for i in 0..archive.len() {
        let f = archive.by_index(i)?;
        let Some(rel) = f.enclosed_name().map(|p| p.to_string_lossy().replace('\\', "/")) else {
            continue;
        };
        if rel == "manifest.json" || rel.ends_with("/manifest.json") {
            if let Some(h) = &hint_norm
                && (rel == format!("{h}/manifest.json") || rel.ends_with(&format!("/{h}/manifest.json")))
            {
                best = Some(rel);
                break;
            }
            if best.as_ref().is_none_or(|b| rel.len() < b.len()) {
                best = Some(rel);
            }
        }
    }
    let m_name = best.context("archive does not contain manifest.json")?;
    let mut raw = String::new();
    std::io::Read::read_to_string(&mut archive.by_name(&m_name)?, &mut raw)?;
    Ok(serde_json::from_str::<ExtManifest>(&raw)?)
}

/// Downloads a store entry cleanly and installs it into `exts_dir`.
pub async fn download_and_install(
    http: &reqwest::Client,
    entry: &StoreEntry,
    exts_dir: &Path,
) -> Result<String> {
    let expected_id = is_builtin_repo(&entry.repo_url).then_some(entry.id.as_str());
    if let Some(id) = expected_id {
        ensure!(is_default_extension(id), "extension is not in the built-in Store");
    }
    match &entry.download {
        StoreDownload::Zip { url, sub_hint } => {
            let bytes = http
                .get(url)
                .header("User-Agent", "MusicKioku-extension-store")
                .timeout(Duration::from_secs(25))
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await?;
            super::install_from_zip_bytes(&bytes, exts_dir, sub_hint.as_deref(), expected_id)
        }
        StoreDownload::RawFiles { files } => {
            ensure!(!files.is_empty(), "store entry has no downloadable files");
            let temp_dir = exts_dir.join(format!(".tmp-install-{}", crate::unix_secs()));
            let _ = std::fs::remove_dir_all(&temp_dir);
            std::fs::create_dir_all(&temp_dir)?;
            for (rel, dl_url) in files {
                let rel_path = Path::new(rel);
                ensure!(
                    !rel.contains("..") && !rel_path.is_absolute(),
                    "unsafe relative path in store entry: {rel}"
                );
                let data = http
                    .get(dl_url)
                    .header("User-Agent", "MusicKioku-extension-store")
                    .timeout(Duration::from_secs(20))
                    .send()
                    .await?
                    .error_for_status()?
                    .bytes()
                    .await?;
                let dst = temp_dir.join(rel_path);
                if let Some(p) = dst.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(&dst, &data)?;
            }
            let res = super::install_from_folder(&temp_dir, exts_dir, expected_id);
            let _ = std::fs::remove_dir_all(&temp_dir);
            res
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_gitlab_codeberg_and_shorthand_links() {
        assert_eq!(
            parse_repo_input("https://github.com/owner/my-ext").unwrap(),
            RepoSource::GitHub {
                owner: "owner".into(),
                repo: "my-ext".into(),
                branch: None,
                subpath: None,
            }
        );
        assert_eq!(
            parse_repo_input("owner/my-ext").unwrap(),
            RepoSource::GitHub {
                owner: "owner".into(),
                repo: "my-ext".into(),
                branch: None,
                subpath: None,
            }
        );
        assert_eq!(
            parse_repo_input("https://github.com/org/mono/tree/dev/exts/flac").unwrap(),
            RepoSource::GitHub {
                owner: "org".into(),
                repo: "mono".into(),
                branch: Some("dev".into()),
                subpath: Some("exts/flac".into()),
            }
        );
        assert_eq!(
            parse_repo_input("https://gitlab.com/team/audio-plugin/-/tree/main").unwrap(),
            RepoSource::GitLab {
                host: "gitlab.com".into(),
                project_path: "team/audio-plugin".into(),
                branch: Some("main".into()),
                subpath: None,
            }
        );
        assert_eq!(
            parse_repo_input("https://codeberg.org/kotazi/mornye-integration").unwrap(),
            RepoSource::Codeberg {
                host: "codeberg.org".into(),
                owner: "kotazi".into(),
                repo: "mornye-integration".into(),
                branch: None,
                subpath: None,
            }
        );
        assert_eq!(
            parse_repo_input("https://example.com/plugins/store.json").unwrap(),
            RepoSource::DirectJson("https://example.com/plugins/store.json".into())
        );
    }

    #[test]
    fn parses_store_index_catalog_with_zip_or_raw_files() {
        let val = serde_json::json!({
            "extensions": [
                {
                    "id": "demo.flac",
                    "name": "Demo FLAC",
                    "version": "1.2.3",
                    "author": "Tester",
                    "description": "Lossless test",
                    "downloadUrl": "https://example.com/demo.zip",
                    "provides": ["audio.source"]
                }
            ]
        });
        let entries = parse_store_index_value(&val, RepoKind::GitHub, "https://github.com/a/b").unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "demo.flac");
        assert_eq!(entries[0].repo_kind, RepoKind::GitHub);
    }

    #[test]
    fn builtin_hidden_store_seeds_only_packaged_extensions() {
        assert!(is_builtin_repo(BUILTIN_STORE_REPO));
        assert!(is_builtin_repo("https://github.com/vtungo7/ytm-rs-extensions.git"));
        assert!(is_builtin_repo("vtungo7/ytm-rs-extensions"));
        assert!(!is_builtin_repo("https://github.com/someone/else"));

        let mut repos = Vec::new();
        let mut entries = Vec::new();
        assert!(ensure_builtin_catalog(&mut repos, &mut entries));
        assert_eq!(repos.len(), 1);
        assert!(repos[0].hidden);
        assert_eq!(repos[0].entry_count, 2);
        assert_eq!(entries.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), DEFAULT_IDS);
        let raw: Value = serde_json::from_str(BUILTIN_STORE_JSON).unwrap();
        assert_eq!(raw["extensions"].as_array().unwrap().len(), 2);
        assert!(!ensure_builtin_catalog(&mut repos, &mut entries));
    }

    const DEFAULT_IDS: [&str; 2] = ["audio.lossless.flac", "aura.eclipse.tigro"];
    const OTHER_IDS: [&str; 3] = ["community.spotiflacbridge", "codeberg.kotazi_dev.lossless", "fixture.custom"];

    #[tokio::test]
    async fn builtin_refresh_cache_restart_and_reinstall_keep_custom_sources_independent() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let root = std::env::temp_dir().join(format!("musickioku-store-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("ext_stores.json");
        let (mut repos, _) = load_store_state(&path);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let index = DEFAULT_IDS.into_iter().chain(OTHER_IDS).map(|id| serde_json::json!({
            "id": id, "version": "fixture-online", "files": {
                "main.js": format!("{base}/{id}/main.js"),
                "manifest.json": format!("{base}/{id}/manifest.json")
            }
        })).collect::<Vec<_>>();
        let server = tokio::spawn(async move {
            loop {
                let (socket, _) = listener.accept().await.unwrap();
                let mut io = BufReader::new(socket);
                let mut request = String::new();
                io.read_line(&mut request).await.unwrap();
                let route = request.split_whitespace().nth(1).unwrap();
                let body = if route == "/store.json" {
                    serde_json::to_string(&index).unwrap()
                } else if let Some(id) = route.strip_suffix("/manifest.json") {
                    serde_json::json!({"id":id.trim_start_matches('/'),"name":"Fixture"}).to_string()
                } else {
                    "// fixture".into()
                };
                let mut line = String::new();
                while io.read_line(&mut line).await.unwrap() > 2 {
                    line.clear();
                }
                let response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                io.get_mut().write_all(response.as_bytes()).await.unwrap();
            }
        });
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let url = format!("{base}/store.json");
        let mut refreshed = fetch_github_index(&http, &url, BUILTIN_STORE_REPO).await.unwrap();
        assert_eq!(refreshed.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), DEFAULT_IDS);
        let custom = fetch_repo_catalog(&http, &RepoSource::DirectJson(url)).await.unwrap();
        assert_eq!(custom.len(), 5);
        refreshed.extend_from_slice(&custom[2..]);
        let mut stale = custom[2].clone();
        stale.repo_url = BUILTIN_STORE_REPO.to_owned();
        refreshed.push(stale.clone());
        repos[0].entry_count = 5;
        save_store_state(&path, &repos, &refreshed);
        let mut state: StoreDiskState = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(state.repos[0].entry_count, 2);
        assert_eq!(state.cached_entries.len(), 5);
        state.cached_entries.push(stale.clone());
        state.repos[0].entry_count = 3;
        std::fs::write(&path, serde_json::to_vec(&state).unwrap()).unwrap();
        let (loaded, entries) = load_store_state(&path);
        assert_eq!(loaded[0].entry_count, 2);
        assert_eq!(entries.len(), 5);
        assert!(entries.iter().all(|e| e.version == "fixture-online"));
        let dir = root.join("extensions");
        assert!(download_and_install(&http, &stale, &dir).await.is_err());
        stale.id = DEFAULT_IDS[0].to_owned();
        assert!(download_and_install(&http, &stale, &dir).await.is_err());
        assert!(!dir.join(OTHER_IDS[0]).exists());
        for entry in &entries {
            let installed = download_and_install(&http, entry, &dir).await.unwrap();
            assert_eq!(installed, entry.id);
            let storage = dir.join(&installed).join("storage.json");
            std::fs::write(&storage, "{}").unwrap();
            assert_eq!(download_and_install(&http, entry, &dir).await.unwrap(), installed);
            assert_eq!(std::fs::read_to_string(storage).unwrap(), "{}");
        }
        server.abort();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn builtin_zip_checks_the_selected_manifest_before_writing() {
        use std::io::{Cursor, Write};
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("manifest.json", options).unwrap();
        zip.write_all(br#"{"id":"community.spotiflacbridge","name":"Fixture"}"#).unwrap();
        zip.start_file("main.js", options).unwrap();
        zip.write_all(b"// fixture").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let dir = std::env::temp_dir().join(format!("musickioku-store-zip-{}", uuid::Uuid::new_v4()));
        assert!(super::super::install_from_zip_bytes(&bytes, &dir, None, Some(DEFAULT_IDS[0])).is_err());
        assert!(!dir.exists());
        assert_eq!(super::super::install_from_zip_bytes(&bytes, &dir, None, None).unwrap(), OTHER_IDS[0]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    #[ignore = "live network check against BUILTIN_STORE_REPO on GitHub"]
    async fn builtin_store_live_fetch_and_install() {
        let http = reqwest::Client::new();
        let src = parse_repo_input(BUILTIN_STORE_REPO).unwrap();
        let entries = fetch_repo_catalog(&http, &src).await.expect("live fetch store catalog failed");
        assert_eq!(entries.len(), 2);

        let tmp = std::env::temp_dir().join(format!("ytm-store-live-{}", crate::unix_secs()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let flac = entries.iter().find(|e| e.id == "audio.lossless.flac").unwrap();
        let installed_id = download_and_install(&http, flac, &tmp).await.expect("live install failed");
        assert_eq!(installed_id, "audio.lossless.flac");
        assert!(tmp.join("audio.lossless.flac").join("manifest.json").exists());
        assert!(tmp.join("audio.lossless.flac").join("main.js").exists());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
