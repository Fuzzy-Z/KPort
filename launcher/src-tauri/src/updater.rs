use std::{
    cmp::Ordering,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tempfile::NamedTempFile;
use zip::ZipArchive;

use crate::{config::Config, process};

/// Sherex AMD: updates come from the Sherex AMD releases (AMD engine, translator and shaders),
/// never from VODKA's (NVIDIA builds).
pub const REPO: &str = "lyrio4148-code/Sherex-AMD";

/// KPort: this launcher runs a locally built engine; the Sherex updater, version catalog and
/// "Limpeza total" are off so they never replace it or delete the shared pipeline cache.
pub const KPORT: bool = true;

/// Where releases are published. GitHub is asked first; the mirror on
/// git.gtahub.st (Forgejo, same release JSON shape) is used when GitHub
/// cannot be reached or its download fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    GitHub,
    /// Sherex AMD: unused (VODKA's mirror publishes VODKA's NVIDIA builds).
    #[allow(dead_code)]
    Mirror,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Source::GitHub => "GitHub",
            Source::Mirror => "git.gtahub.st",
        }
    }

    fn latest_api(self) -> String {
        match self {
            Source::GitHub => format!("https://api.github.com/repos/{REPO}/releases/latest"),
            Source::Mirror => "https://git.gtahub.st/api/v1/repos/skuza/vodka/releases/latest".to_owned(),
        }
    }

    fn latest_page(self) -> String {
        match self {
            Source::GitHub => format!("https://github.com/{REPO}/releases/latest"),
            Source::Mirror => "https://git.gtahub.st/skuza/vodka/releases/latest".to_owned(),
        }
    }
}
/// Sherex AMD: the edition this launcher is, set when it is built (`SHEREX_EDITION`): "amd" (Sherex
/// AMD, the main one) or "rdna" (Sherex RDNA, for older AMD cards). Each updates only to its own
/// releases; the other edition is installed only when the player picks it in the version list.
pub const EDITION: &str = match option_env!("SHEREX_EDITION") {
    Some(edition) => edition,
    None => "amd",
};

/// Sherex AMD: whether this launcher is Sherex RDNA.
pub fn rdna_edition() -> bool {
    EDITION.eq_ignore_ascii_case("rdna")
}

/// Sherex AMD: a Sherex RDNA release is tagged `rdna-<version>`; a Sherex AMD one `<version>`.
const RDNA_TAG: &str = "rdna-";

/// Sherex AMD: the edition a release tag is of.
fn edition_of_tag(tag: &str) -> &'static str {
    if tag.trim().to_ascii_lowercase().starts_with(RDNA_TAG) { "rdna" } else { "amd" }
}

/// Sherex AMD: the version a release tag names (`rdna-1.8.28` and `v1.8.28` name 1.8.28).
fn version_of_tag(tag: &str) -> String {
    let tag = tag.trim();
    let tag = if tag.to_ascii_lowercase().starts_with(RDNA_TAG) { &tag[RDNA_TAG.len()..] } else { tag };
    tag.trim_start_matches(['v', 'V']).to_owned()
}

/// Sherex AMD: the tag of `version` in `edition`.
fn tag_of(edition: &str, version: &str) -> String {
    if edition == "rdna" { format!("{RDNA_TAG}{version}") } else { version.to_owned() }
}

/// Sherex AMD: the full package's file name of `version` in `edition`.
fn asset_name_of(edition: &str, version: &str) -> String {
    if edition == "rdna" { format!("Sherex-RDNA-{version}-win64.zip") } else { format!("Sherex-AMD-{version}-win64.zip") }
}

/// Sherex AMD: the edition's name.
pub fn product(edition: &str) -> &'static str {
    if edition == "rdna" { "Sherex RDNA" } else { "Sherex AMD" }
}

/// Sherex AMD: the release zip is `Sherex-AMD-<version>-win64.zip` ([`is_release_asset`]).
const ASSET_PREFIX: &str = "sherex-amd-";
const ASSET_SUFFIX: &str = "-win64.zip";
pub const CHECKSUMS_NAME: &str = "SHA256SUMS.txt";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Sherex AMD: the launcher's file name in the release.
const LAUNCHER_EXE: &str = "sherex-launcher.exe";
/// Sherex AMD: the AMD replacement shaders' folder (pruned of shaders a release no longer ships).
const SHADER_DIR: &str = "shader-replace-amd-wide";

/// Sherex AMD: the list of a release's own files, shipped in every package
/// ([`prune_stale_files`]).
const MANIFEST: &str = "sherex-files.txt";
/// Sherex AMD: folders that hold the package's files and nothing else: there a file the new
/// release does not list is an old version's, and goes. (D3D12, fsr and xess are left alone:
/// the Runtimes page and players put files there.)
const OWNED_DIRS: [&str; 2] = [SHADER_DIR, "licencas"];

/// Sherex AMD: whether a release asset is the Sherex zip (the full package, not the
/// `-update.zip` one made to be extracted over an install by hand).
fn is_release_asset(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    (lower.starts_with(ASSET_PREFIX) || lower.starts_with("sherex-rdna-"))
        && lower.ends_with(ASSET_SUFFIX)
        && !lower.contains("-update")
}

/// Sherex AMD: a package-relative path as the manifest and the prune compare it.
fn key(rel: &Path) -> String {
    rel.to_string_lossy().replace('\\', "/").to_ascii_lowercase()
}

/// Sherex AMD: deletes what an older version left in [`OWNED_DIRS`]: every file there that
/// `keep` (the new release's files, by [`key`]) does not list. A folder `keep` names nothing in
/// is left as it is. Returns how many files went.
fn prune_owned(install_dir: &Path, keep: &std::collections::HashSet<String>) -> usize {
    let mut removed = 0;
    for dir in OWNED_DIRS {
        let prefix = format!("{}/", dir.to_ascii_lowercase());
        if !keep.iter().any(|k| k.starts_with(&prefix)) {
            continue;
        }
        let mut stack = vec![install_dir.join(dir)];
        while let Some(folder) = stack.pop() {
            for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(rel) = path.strip_prefix(install_dir)
                    && !keep.contains(&key(rel))
                    && fs::remove_file(&path).is_ok()
                {
                    removed += 1;
                }
            }
        }
    }
    removed
}

/// Sherex AMD: on start, the install's own files are the ones its [`MANIFEST`] lists: what an
/// older version left in [`OWNED_DIRS`] (a release extracted over an older one by hand) goes.
/// Nothing happens without a manifest.
pub fn prune_stale_files() {
    if KPORT {
        return;
    }
    let Some(install_dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_owned)) else {
        return;
    };
    let Ok(text) = fs::read_to_string(install_dir.join(MANIFEST)) else { return };
    let keep: std::collections::HashSet<String> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| key(Path::new(l)))
        .collect();
    let _ = prune_owned(&install_dir, &keep);
}

const MAX_RELEASE_ZIP: u64 = 256 * 1024 * 1024;
const MAX_RELEASE_MEMBER: u64 = 128 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_url: String,
    pub notes: String,
    pub asset_url: Option<String>,
    /// Sherex AMD: the zip's file name (its line in SHA256SUMS.txt).
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub checksums_url: Option<String>,
    /// Which release host this came from ("GitHub" or "git.gtahub.st").
    pub source: String,
    /// Sherex AMD: the release `sherex-compat.json` names for this PC (not merely the latest).
    pub recommended: bool,
    /// The release for this PC is older than the one installed (installed only when asked).
    pub downgrade: bool,
    /// Why that release suits this PC.
    pub why_pt: String,
    pub why_en: String,
    /// Sherex AMD: the edition of the release offered ("amd" or "rdna") and of this launcher.
    pub edition: String,
    pub current_edition: String,
    /// Sherex AMD: the release offered is a test one (a GitHub pre-release).
    pub prerelease: bool,
    /// Sherex AMD: this PC's card is an older AMD one, for which Sherex RDNA is the version to
    /// install (offered in the version list, never installed by itself).
    pub suggest_rdna: bool,
}

/// Sherex AMD: a release in the version list (`list_releases`): any version, older ones and
/// test ones included, of either edition.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseEntry {
    pub tag: String,
    pub version: String,
    pub edition: String,
    pub prerelease: bool,
    pub name: String,
    pub published: String,
    pub notes: String,
    pub url: String,
    pub asset_url: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub checksums_url: Option<String>,
    /// The version and edition installed now.
    pub installed: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub stage: String,
    pub message: String,
    pub bytes: u64,
    pub total: Option<u64>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: String,
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let (core, pre) = match stripped.split_once('-') {
        Some((c, p)) => (c, p.to_owned()),
        None => (stripped, String::new()),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(SemVer {
        major,
        minor,
        patch,
        pre,
    })
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

fn parse_checksum(contents: &str, filename: &str) -> Option<String> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next().unwrap_or("").trim_start_matches('*');
        if hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && (name.eq_ignore_ascii_case(filename)
                || Path::new(name)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(filename)))
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn allowed_update_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    matches!(
        host,
        "api.github.com"
            | "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "uploads.github.com"
            | "git.gtahub.st"
    )
}

fn http_client(timeout: Duration) -> Result<Client> {
    Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(timeout)
        .user_agent(format!("Sherex-AMD-Launcher/{CURRENT_VERSION}"))
        .build()
        .context("Creating HTTP client for updater")
}

/// Remove any `.old` / `.new` launcher artifact left behind by a previous self-update.
pub fn cleanup_old_launcher() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let old = append_suffix(&exe, ".old");
    if old.is_file() {
        let _ = fs::remove_file(&old);
    }
    let staged = append_suffix(&exe, ".new");
    if staged.is_file() {
        let _ = fs::remove_file(&staged);
    }
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// The Sherex AMD release for this PC: the one `sherex-compat.json` names for it
/// (`crate::compat`, the manifest read again or kept in `base`), else the latest on GitHub.
///
/// Sherex AMD: with `test` (the test channel) the newest release of this edition, test ones
/// included; Sherex RDNA always looks among its own releases.
pub fn check(base: &Path, test: bool) -> Result<UpdateInfo> {
    // KPort: no updates from the Sherex releases (they would replace the KPort engine).
    if KPORT {
        let _ = (base, test);
        return Ok(nothing_newer());
    }
    let pc = crate::compat::Pc::detect();
    let mut info = if test || rdna_edition() {
        match newest(test) {
            Ok(Some(info)) => info,
            Ok(None) => nothing_newer(),
            // The main edition's stable release answers when the list cannot be had.
            Err(_) if !rdna_edition() => stable(base, &pc)?,
            Err(error) => return Err(error),
        }
    } else {
        stable(base, &pc)?
    };
    info.suggest_rdna = !rdna_edition() && older_amd(&pc.gpu);
    Ok(info)
}

/// Sherex AMD: the main edition's release for this PC (`sherex-compat.json`), else its latest.
fn stable(base: &Path, pc: &crate::compat::Pc) -> Result<UpdateInfo> {
    let rule = crate::compat::load(base).and_then(|manifest| manifest.rule_for(pc).cloned());
    recommend(check_latest(), rule)
}

/// Sherex AMD: the newest release of this edition (test ones with `test`), from the list.
fn newest(test: bool) -> Result<Option<UpdateInfo>> {
    let newest = list_releases()?
        .into_iter()
        .filter(|r| r.edition.eq_ignore_ascii_case(EDITION) && (test || !r.prerelease))
        .max_by(|a, b| {
            parse_semver(&a.version).cmp(&parse_semver(&b.version)).then(b.prerelease.cmp(&a.prerelease))
        });
    Ok(newest.map(|r| from_entry(&r)))
}

/// Sherex AMD: no release newer than the installed one.
fn nothing_newer() -> UpdateInfo {
    let mut info = release_by_tag(&tag_of(EDITION, CURRENT_VERSION));
    info.update_available = false;
    info
}

/// Sherex AMD: a release of the list as an update to install.
fn from_entry(r: &ReleaseEntry) -> UpdateInfo {
    let same_edition = r.edition.eq_ignore_ascii_case(EDITION);
    UpdateInfo {
        current_version: CURRENT_VERSION.to_owned(),
        latest_version: r.version.clone(),
        update_available: !same_edition || is_newer(CURRENT_VERSION, &r.version),
        release_name: r.name.clone(),
        release_url: r.url.clone(),
        notes: r.notes.clone(),
        asset_url: Some(r.asset_url.clone()),
        asset_name: Some(r.asset_name.clone()),
        asset_size: Some(r.asset_size),
        checksums_url: r.checksums_url.clone(),
        source: "GitHub".to_owned(),
        recommended: false,
        downgrade: same_edition && is_newer(&r.version, CURRENT_VERSION),
        why_pt: String::new(),
        why_en: String::new(),
        edition: r.edition.clone(),
        current_edition: EDITION.to_owned(),
        prerelease: r.prerelease,
        suggest_rdna: false,
    }
}

/// Sherex AMD: every release on GitHub with a full package (both editions, test and older ones),
/// newest first.
///
/// GitHub's API answers 60 calls an hour to an address (often shared by a whole provider's
/// customers), then HTTP 403. So the last answer is kept on disk with its ETag: asking again with
/// it costs nothing when nothing changed (HTTP 304). When the API refuses, the kept list answers,
/// with the newer releases of the public release feed (no API, no limit) added to it.
pub fn list_releases() -> Result<Vec<ReleaseEntry>> {
    if KPORT {
        return Ok(Vec::new());
    }
    let cached = read_list_cache();
    match list_from_api(cached.as_ref()) {
        Ok(list) => Ok(list),
        Err(api) => {
            let mut list = cached
                .and_then(|c| serde_json::from_str::<Vec<GitHubRelease>>(&c.body).ok())
                .map(entries)
                .unwrap_or_default();
            match list_from_feed() {
                Ok(feed) => {
                    for entry in feed {
                        if !list.iter().any(|known| known.tag == entry.tag) {
                            list.push(entry);
                        }
                    }
                }
                Err(feed) if list.is_empty() => {
                    bail!("Não deu para listar as versões no GitHub agora ({api:#}; feed: {feed:#}). Tente de novo em alguns minutos.")
                }
                Err(_) => {}
            }
            sort_entries(&mut list);
            Ok(list)
        }
    }
}

/// Sherex AMD: the release list's last answer from GitHub's API, kept on disk.
#[derive(Deserialize, Serialize)]
struct ListCache {
    etag: String,
    body: String,
}

fn list_cache_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("sherex-amd").join("cache").join("releases-list.json"))
}

fn read_list_cache() -> Option<ListCache> {
    serde_json::from_slice(&fs::read(list_cache_path()?).ok()?).ok()
}

fn write_list_cache(cache: &ListCache) {
    let Some(path) = list_cache_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(bytes) = serde_json::to_vec(cache) {
        let _ = write_atomic_file(&path, &bytes);
    }
}

fn list_from_api(cached: Option<&ListCache>) -> Result<Vec<ReleaseEntry>> {
    let client = http_client(Duration::from_secs(20))?;
    let mut request = client
        .get(format!("https://api.github.com/repos/{REPO}/releases?per_page=100"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(cache) = cached.filter(|c| !c.etag.is_empty()) {
        request = request.header("If-None-Match", &cache.etag);
    }
    let response = request.send().context("Listando as versões do Sherex no GitHub")?;
    if response.status() == reqwest::StatusCode::NOT_MODIFIED
        && let Some(cache) = cached
    {
        let releases: Vec<GitHubRelease> = serde_json::from_str(&cache.body).context("Lendo a lista guardada")?;
        return Ok(entries(releases));
    }
    ensure!(response.status().is_success(), "o GitHub respondeu HTTP {}", response.status());
    let etag = response
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let body = response.text().context("Lendo a lista de versões")?;
    let releases: Vec<GitHubRelease> = serde_json::from_str(&body).context("Lendo a lista de versões")?;
    write_list_cache(&ListCache { etag, body });
    Ok(entries(releases))
}

/// Sherex AMD: the releases of the public feed (`releases.atom`: the latest ten, no API), each
/// at its usual download addresses. A test release is one whose title says so ("teste").
fn list_from_feed() -> Result<Vec<ReleaseEntry>> {
    let client = http_client(Duration::from_secs(20))?;
    let response = client
        .get(format!("https://github.com/{REPO}/releases.atom"))
        .send()
        .context("Lendo o feed de versões do GitHub")?;
    ensure!(response.status().is_success(), "o feed respondeu HTTP {}", response.status());
    Ok(feed_entries(&response.text().context("Lendo o feed de versões")?))
}

fn feed_entries(xml: &str) -> Vec<ReleaseEntry> {
    let between = |text: &str, open: &str, close: &str| -> Option<String> {
        let start = text.find(open)? + open.len();
        let end = text[start..].find(close)? + start;
        Some(text[start..end].to_owned())
    };
    let mut list: Vec<ReleaseEntry> = xml
        .split("<entry>")
        .skip(1)
        .filter_map(|entry| {
            let link = between(entry, "/releases/tag/", "\"")?;
            let tag = link.split(['?', '#', '/']).next()?.to_owned();
            if tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b)) {
                return None;
            }
            let edition = edition_of_tag(&tag);
            let version = version_of_tag(&tag);
            parse_semver(&version)?;
            let title = between(entry, "<title>", "</title>").map(|t| unescape_xml(&t)).unwrap_or_default();
            let notes = between(entry, "<content type=\"html\">", "</content>")
                .map(|c| unescape_xml(&strip_html(&unescape_xml(&c))))
                .unwrap_or_default();
            let release = release_by_tag(&tag);
            Some(ReleaseEntry {
                installed: edition.eq_ignore_ascii_case(EDITION) && version == CURRENT_VERSION,
                prerelease: title.to_ascii_lowercase().contains("teste") || title.to_ascii_lowercase().contains("test"),
                name: if title.trim().is_empty() { release.release_name.clone() } else { title },
                url: release.release_url.clone(),
                notes,
                published: between(entry, "<updated>", "</updated>").unwrap_or_default(),
                asset_url: release.asset_url.clone().unwrap_or_default(),
                asset_name: release.asset_name.clone().unwrap_or_default(),
                asset_size: 0,
                checksums_url: release.checksums_url.clone(),
                edition: edition.to_owned(),
                tag,
                version,
            })
        })
        .collect();
    sort_entries(&mut list);
    list
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

/// The text of a release's HTML notes, one line a block.
fn strip_html(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let name = tag.trim_start_matches('/').split_whitespace().next().unwrap_or("").to_ascii_lowercase();
                if matches!(name.as_str(), "p" | "li" | "br" | "h1" | "h2" | "h3" | "h4" | "ul" | "ol") && !out.ends_with('\n') {
                    out.push('\n');
                }
                if name == "li" && !tag.starts_with('/') {
                    out.push_str("- ");
                }
            }
            _ if in_tag => tag.push(c),
            _ => out.push(c),
        }
    }
    out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn sort_entries(list: &mut [ReleaseEntry]) {
    list.sort_by(|a, b| parse_semver(&b.version).cmp(&parse_semver(&a.version)).then(a.edition.cmp(&b.edition)));
}

/// Sherex AMD: the releases with their full package, newest first.
fn entries(releases: Vec<GitHubRelease>) -> Vec<ReleaseEntry> {
    let mut list: Vec<ReleaseEntry> = releases
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let edition = edition_of_tag(&r.tag_name);
            let version = version_of_tag(&r.tag_name);
            parse_semver(&version)?;
            let exact = asset_name_of(edition, &version);
            let asset = r.assets.iter().find(|a| a.name.eq_ignore_ascii_case(&exact)).or_else(|| {
                let prefix = if edition == "rdna" { "sherex-rdna-" } else { ASSET_PREFIX };
                r.assets.iter().find(|a| is_release_asset(&a.name) && a.name.to_ascii_lowercase().starts_with(prefix))
            })?;
            let checksums = r.assets.iter().find(|a| a.name.eq_ignore_ascii_case(CHECKSUMS_NAME));
            Some(ReleaseEntry {
                installed: edition.eq_ignore_ascii_case(EDITION) && version == CURRENT_VERSION,
                name: if r.name.trim().is_empty() { format!("{} {version}", product(edition)) } else { r.name.clone() },
                url: r.html_url.clone(),
                notes: r.body.clone(),
                published: r.published_at.clone().unwrap_or_default(),
                asset_url: asset.browser_download_url.clone(),
                asset_name: asset.name.clone(),
                asset_size: asset.size,
                checksums_url: checksums.map(|a| a.browser_download_url.clone()),
                prerelease: r.prerelease,
                edition: edition.to_owned(),
                tag: r.tag_name.clone(),
                version,
            })
        })
        .collect();
    sort_entries(&mut list);
    list
}

/// Sherex AMD: an older AMD card, without the mesh shaders and hardware ray tracing the game's
/// renderer uses (RDNA 1: RX 5300-5700; Polaris: RX 460-590; Vega; older GCN), for which Sherex
/// RDNA is the version to install.
pub fn older_amd(gpu: &str) -> bool {
    let gpu = gpu.to_ascii_lowercase();
    if !(gpu.contains("radeon") || gpu.contains("amd")) {
        return false;
    }
    if gpu.contains("vega") || gpu.contains("radeon vii") || gpu.contains("r9 ") || gpu.contains("r7 ") {
        return true;
    }
    let Some(at) = gpu.find("rx ") else { return false };
    let number: String = gpu[at + 3..].chars().take_while(char::is_ascii_digit).collect();
    match number.parse::<u32>() {
        Ok(n) if number.len() == 3 => (400..600).contains(&n),
        Ok(n) if number.len() == 4 => (5000..6000).contains(&n),
        _ => false,
    }
}

/// `latest` (or its error) with `rule`'s release in its place where it names another one.
fn recommend(latest: Result<UpdateInfo>, rule: Option<crate::compat::Rule>) -> Result<UpdateInfo> {
    let Some(rule) = rule else { return latest };
    let version = rule.version.trim().trim_start_matches(['v', 'V']).to_owned();
    let mut info = match latest {
        Ok(info) if version.is_empty() || info.latest_version == version => info,
        Err(error) if version.is_empty() => return Err(error),
        _ => {
            ensure!(parse_semver(&version).is_some(), "sherex-compat.json names a release that is no version: {version}");
            release_by_tag(&version)
        }
    };
    info.recommended = true;
    info.downgrade = is_newer(&info.latest_version, CURRENT_VERSION);
    info.update_available = info.update_available || info.downgrade;
    info.why_pt = rule.why_pt;
    info.why_en = rule.why_en;
    Ok(info)
}

/// The latest Sherex AMD release on GitHub. (Sherex AMD: no mirror: the one VODKA uses
/// publishes VODKA's NVIDIA builds.)
fn check_latest() -> Result<UpdateInfo> {
    check_source(Source::GitHub).or_else(|api| {
        check_by_redirect().map_err(|page| anyhow!("Could not check for updates on GitHub: {api:#}; the release page: {page:#}"))
    })
}

/// Sherex AMD: the release tagged `version`, at its usual download addresses (no API call).
fn release_by_tag(tag: &str) -> UpdateInfo {
    let edition = edition_of_tag(tag);
    let version = version_of_tag(tag);
    let version = version.as_str();
    let asset_name = asset_name_of(edition, version);
    let download = format!("https://github.com/{REPO}/releases/download/{tag}");
    UpdateInfo {
        current_version: CURRENT_VERSION.to_owned(),
        latest_version: version.to_owned(),
        update_available: edition != EDITION || is_newer(CURRENT_VERSION, version),
        release_name: format!("{} {version}", product(edition)),
        release_url: format!("https://github.com/{REPO}/releases/tag/{tag}"),
        notes: String::new(),
        asset_url: Some(format!("{download}/{asset_name}")),
        asset_name: Some(asset_name),
        asset_size: None,
        checksums_url: Some(format!("{download}/{CHECKSUMS_NAME}")),
        source: "GitHub".to_owned(),
        recommended: false,
        downgrade: false,
        why_pt: String::new(),
        why_en: String::new(),
        edition: edition.to_owned(),
        current_edition: EDITION.to_owned(),
        prerelease: false,
        suggest_rdna: false,
    }
}

/// Sherex AMD: the latest release without GitHub's API (which allows 60 calls an hour to an
/// address, often shared by a whole provider's customers): `releases/latest` redirects to the
/// latest tag's page, and the release's files are at their usual download addresses.
fn check_by_redirect() -> Result<UpdateInfo> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(20))
        .user_agent(format!("Sherex-AMD-Launcher/{CURRENT_VERSION}"))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .context("Creating HTTP client for updater")?;
    let page = Source::GitHub.latest_page();
    let response = client.get(&page).send().context("Opening the latest release page")?;
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .context("The latest release page did not redirect to a release")?;
    let tag = tag_from_release_url(location).context("No release tag in the latest release page's redirect")?;
    Ok(release_by_tag(&tag))
}

/// Sherex AMD: the tag in `https://github.com/<repo>/releases/tag/<tag>`.
fn tag_from_release_url(url: &str) -> Option<String> {
    let tag = url.split("/releases/tag/").nth(1)?.split(['?', '#', '/']).next()?;
    (!tag.is_empty() && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))).then(|| tag.to_owned())
}

fn check_source(source: Source) -> Result<UpdateInfo> {
    let url = source.latest_api();
    let client = http_client(Duration::from_secs(20))?;
    let mut request = client.get(&url).header("Accept", "application/json");
    if source == Source::GitHub {
        request = request
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
    }
    let name = source.name();
    let response = request
        .send()
        .with_context(|| format!("Checking {name} for Sherex AMD updates"))?;
    ensure!(
        response.status().is_success(),
        "{name} returned HTTP {}",
        response.status()
    );
    let body = response
        .text()
        .with_context(|| format!("Reading the {name} release response"))?;
    let release: GitHubRelease = serde_json::from_str(&body)
        .with_context(|| format!("Parsing the {name} release metadata"))?;
    let latest_version = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_owned();
    // Sherex AMD: the full package named after this release first, any full package else.
    let exact = format!("{ASSET_PREFIX}{latest_version}{ASSET_SUFFIX}");
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(&exact))
        .or_else(|| release.assets.iter().find(|a| is_release_asset(&a.name)));
    let checksums = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(CHECKSUMS_NAME));
    let update_available = is_newer(CURRENT_VERSION, &latest_version) && asset.is_some();

    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_owned(),
        latest_version,
        update_available,
        release_name: if release.name.trim().is_empty() {
            release.tag_name
        } else {
            release.name
        },
        release_url: if release.html_url.is_empty() {
            source.latest_page()
        } else {
            release.html_url
        },
        notes: release.body,
        asset_url: asset.map(|a| a.browser_download_url.clone()),
        asset_name: asset.map(|a| a.name.clone()),
        asset_size: asset.map(|a| a.size),
        checksums_url: checksums.map(|a| a.browser_download_url.clone()),
        source: name.to_owned(),
        recommended: false,
        downgrade: false,
        why_pt: String::new(),
        why_en: String::new(),
        edition: "amd".to_owned(),
        current_edition: EDITION.to_owned(),
        prerelease: release.prerelease,
        suggest_rdna: false,
    })
}

fn emit_progress(app: &AppHandle, stage: &str, message: impl Into<String>, bytes: u64, total: Option<u64>) {
    let _ = app.emit(
        "update-progress",
        UpdateProgress {
            stage: stage.to_owned(),
            message: message.into(),
            bytes,
            total,
        },
    );
}

fn download_verified_zip(
    app: &AppHandle,
    client: &Client,
    info: &UpdateInfo,
    dir: &Path,
) -> Result<NamedTempFile> {
    let asset_url = info
        .asset_url
        .as_deref()
        .context("Release is missing Sherex-AMD-<version>-win64.zip")?;
    let asset_name = info.asset_name.as_deref().context("Release is missing Sherex-AMD-<version>-win64.zip")?;
    ensure!(
        allowed_update_url(asset_url),
        "Refusing download from an unknown host"
    );

    let checksums_url = info
        .checksums_url
        .as_deref()
        .context("Release is missing SHA256SUMS.txt — cannot verify update integrity")?;
    ensure!(
        allowed_update_url(checksums_url),
        "Refusing checksums from an unknown host"
    );

    emit_progress(
        app,
        "checking",
        format!("Fetching checksums for v{}…", info.latest_version),
        0,
        info.asset_size,
    );
    let sums_resp = client
        .get(checksums_url)
        .send()
        .context("Downloading SHA256SUMS.txt")?;
    ensure!(
        sums_resp.status().is_success(),
        "SHA256SUMS.txt download returned HTTP {}",
        sums_resp.status()
    );
    let sums_text = sums_resp.text().context("Reading SHA256SUMS.txt")?;
    let expected_hash = parse_checksum(&sums_text, asset_name)
        .with_context(|| format!("SHA256SUMS.txt did not contain a SHA-256 entry for {asset_name}"))?;

    emit_progress(
        app,
        "downloading",
        format!("Downloading Sherex AMD v{}…", info.latest_version),
        0,
        info.asset_size,
    );
    let mut response = client
        .get(asset_url)
        .send()
        .with_context(|| format!("Downloading {asset_name}"))?;
    ensure!(
        response.status().is_success(),
        "Update download returned HTTP {}",
        response.status()
    );
    let total = response.content_length().or(info.asset_size);
    if let Some(len) = total {
        ensure!(len <= MAX_RELEASE_ZIP, "Update archive exceeds size limit");
    }

    let mut temp = NamedTempFile::new_in(dir)
        .or_else(|_| NamedTempFile::new())
        .context("Creating temporary download file")?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let mut last_emit = Instant::now();
    loop {
        let n = response
            .read(&mut buffer)
            .context("Reading update archive")?;
        if n == 0 {
            break;
        }
        downloaded += n as u64;
        ensure!(
            downloaded <= MAX_RELEASE_ZIP,
            "Update archive exceeded size limit"
        );
        hasher.update(&buffer[..n]);
        temp.write_all(&buffer[..n])
            .context("Writing update archive")?;
        if last_emit.elapsed() >= Duration::from_millis(100) {
            emit_progress(
                app,
                "downloading",
                format!("Downloading Sherex AMD v{}…", info.latest_version),
                downloaded,
                total,
            );
            last_emit = Instant::now();
        }
    }
    temp.flush().context("Flushing update archive")?;
    temp.as_file_mut().seek(SeekFrom::Start(0))?;

    emit_progress(
        app,
        "verifying",
        "Verifying SHA-256 checksum…",
        downloaded,
        total,
    );
    let actual_hash = format!("{:x}", hasher.finalize());
    ensure!(
        actual_hash.eq_ignore_ascii_case(&expected_hash),
        "SHA-256 mismatch for {asset_name}: expected {expected_hash}, got {actual_hash}"
    );

    Ok(temp)
}

/// Relative path allowed to be extracted from a Sherex AMD release archive (the zip's top
/// folder, `Sherex-AMD-<version>/`, is taken off). Only the program's own files: never
/// `launcher-config.json`, `logs/`, `webview/`, `jogo.txt`, `data/`, `cache/` or game files
/// (saves, F10 settings and caches live in `%LOCALAPPDATA%\sherex-amd` anyway).
fn allowed_release_entry(raw: &str) -> Option<PathBuf> {
    let normalized = raw.replace('\\', "/");
    let trimmed = normalized.trim_start_matches("./");
    if trimmed.is_empty() || trimmed.ends_with('/') {
        return None;
    }
    let path = Path::new(trimmed);
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            _ => return None,
        }
    }
    // The release zip holds one folder named after the release.
    if clean
        .components()
        .next()
        .and_then(|c| c.as_os_str().to_str())
        .is_some_and(|top| {
            let top = top.to_ascii_lowercase();
            (top.starts_with("sherex-amd") || top.starts_with("sherex-rdna")) && clean.components().count() > 1
        })
    {
        clean = clean.components().skip(1).collect();
    }
    let mut iter = clean.components();
    let first = iter.next()?.as_os_str().to_str()?;
    let second = iter.next();
    match (first, second) {
        ("vodka.exe" | LAUNCHER_EXE | "LEIA-ME.txt" | "JOGAR-sem-launcher.cmd" | MANIFEST, None) => Some(clean),
        (SHADER_DIR | "D3D12" | "fsr" | "xess" | "licencas", Some(_)) => Some(clean),
        _ => None,
    }
}

fn write_atomic_file(dest: &Path, bytes: &[u8]) -> Result<()> {
    let parent = dest
        .parent()
        .context("Missing destination parent directory")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("Creating folder {}", parent.display()))?;
    let mut temp = NamedTempFile::new_in(parent)
        .with_context(|| format!("Creating temp file in {}", parent.display()))?;
    temp.write_all(bytes)
        .with_context(|| format!("Writing {}", dest.display()))?;
    temp.flush()?;
    match temp.persist(dest) {
        Ok(_) => Ok(()),
        Err(err) => {
            // On Windows `persist` fails if destination is read-only or locked; try explicit replace.
            let file = err.file;
            if dest.exists() {
                fs::remove_file(dest).with_context(|| {
                    format!(
                        "Could not replace {} — close VODKA / the game before updating",
                        dest.display()
                    )
                })?;
            }
            file.persist(dest)
                .map(|_| ())
                .map_err(|e| anyhow!("Replacing {}: {}", dest.display(), e.error))
        }
    }
}

fn self_replace_executable(current_exe: &Path, new_bytes: &[u8]) -> Result<()> {
    let parent = current_exe
        .parent()
        .context("Current launcher path has no parent directory")?;
    let staged = append_suffix(current_exe, ".new");
    let backup = append_suffix(current_exe, ".old");

    {
        let mut f = File::create(&staged)
            .with_context(|| format!("Staging {}", staged.display()))?;
        f.write_all(new_bytes)
            .with_context(|| format!("Writing {}", staged.display()))?;
        f.flush()?;
    }

    if backup.exists() {
        let _ = fs::remove_file(&backup);
    }

    // Windows allows renaming a running executable on the same volume.
    fs::rename(current_exe, &backup).with_context(|| {
        format!(
            "Backing up running launcher in {} before replacement",
            parent.display()
        )
    })?;

    if let Err(err) = fs::rename(&staged, current_exe) {
        let _ = fs::rename(&backup, current_exe);
        let _ = fs::remove_file(&staged);
        return Err(err).with_context(|| format!("Installing updated {}", current_exe.display()));
    }

    Ok(())
}

/// Extract validated payload entries from `archive_file` into `install_dir`.
/// Returns any new `vodka-launcher.exe` bytes separately so the caller can perform
/// self-replacement only after every non-launcher file (including `vodka.exe`) succeeds.
fn apply_archive(archive_file: File, install_dir: &Path) -> Result<(Option<Vec<u8>>, bool)> {
    let mut archive = ZipArchive::new(archive_file).context("Opening downloaded ZIP archive")?;
    let mut entries: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut launcher_bytes: Option<Vec<u8>> = None;
    let mut installed_vodka_exe = false;

    for i in 0..archive.len() {
        let mut member = archive.by_index(i).context("Reading ZIP entry")?;
        if member.is_dir() {
            continue;
        }
        let Some(rel) = allowed_release_entry(member.name()) else {
            continue;
        };
        ensure!(
            member.size() <= MAX_RELEASE_MEMBER,
            "Archive member {} exceeds size limit",
            rel.display()
        );
        let mut bytes = Vec::with_capacity(member.size().min(MAX_RELEASE_MEMBER) as usize);
        member
            .by_ref()
            .take(MAX_RELEASE_MEMBER + 1)
            .read_to_end(&mut bytes)
            .with_context(|| format!("Extracting {}", rel.display()))?;
        ensure!(
            bytes.len() as u64 <= MAX_RELEASE_MEMBER,
            "Archive member {} exceeded size limit",
            rel.display()
        );
        if rel == Path::new(LAUNCHER_EXE) {
            launcher_bytes = Some(bytes);
        } else {
            if rel == Path::new("vodka.exe") {
                installed_vodka_exe = true;
            }
            entries.push((rel, bytes));
        }
    }

    ensure!(
        !entries.is_empty() || launcher_bytes.is_some(),
        "Downloaded release archive contained no Sherex AMD files"
    );

    // Replace vodka.exe first so if an external game process holds a lock we abort cleanly
    // before touching shader-replace/ or the launcher executable.
    entries.sort_by_key(|(rel, _)| if rel == Path::new("vodka.exe") { 0 } else { 1 });

    // Sherex AMD: every file of the new release replaces the old one; what an older release
    // shipped in the package's own folders and this one does not (retired shaders, an old
    // licence) is removed once the new release is written.
    let mut shipped = std::collections::HashSet::new();
    for (rel, bytes) in entries {
        shipped.insert(key(&rel));
        let dest = install_dir.join(&rel);
        write_atomic_file(&dest, &bytes)?;
    }
    prune_owned(install_dir, &shipped);

    Ok((launcher_bytes, installed_vodka_exe))
}

/// Download, SHA-256 verify, extract, self-replace, and relaunch VODKA from the latest GitHub Release.
///
/// Sherex AMD: with `tag`, that release from the version list (an older one, a test one or the
/// other edition), whatever its version; else this channel's newest (`test`).
pub fn install_and_restart(
    app: &AppHandle,
    base: &Path,
    core_exe: &Path,
    tag: Option<&str>,
    test: bool,
) -> Result<UpdateInfo> {
    if KPORT {
        let _ = (app, base, core_exe, tag, test);
        bail!("KPort: atualizacao automatica desligada (o KPort e compilado localmente).");
    }
    let info = match tag {
        Some(tag) => {
            ensure!(
                !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b)),
                "Not a release tag: {tag}"
            );
            match list_releases() {
                Ok(list) => list
                    .iter()
                    .find(|r| r.tag.eq_ignore_ascii_case(tag))
                    .map(from_entry)
                    .with_context(|| format!("No release {tag} with a package on GitHub"))?,
                // GitHub's API refused (60 calls an hour): the release's usual addresses.
                Err(_) => release_by_tag(tag),
            }
        }
        None => {
            let info = check(base, test)?;
            if !info.update_available {
                bail!("{} v{} is already up to date", product(EDITION), info.current_version);
            }
            info
        }
    };

    let current_exe = std::env::current_exe().context("Locating current launcher executable")?;
    // Sherex AMD: the launcher and vodka.exe ship side by side, so the install is the launcher's
    // own folder (a saved vodka.exe path may still name the folder the install was moved from).
    let _ = core_exe;
    let install_dir = current_exe
        .parent()
        .map(Path::to_owned)
        .context("Could not determine the Sherex AMD install directory")?;

    let client = http_client(Duration::from_secs(300))?;
    let temp = download_verified_zip(app, &client, &info, &install_dir)?;

    emit_progress(
        app,
        "installing",
        format!("Installing {} v{}…", product(&info.edition), info.latest_version),
        0,
        None,
    );
    let archive_file = temp.reopen().context("Reopening downloaded update archive")?;
    let (launcher_bytes, installed_vodka_exe) = apply_archive(archive_file, &install_dir)?;
    drop(temp);

    // Migrate saved launcher-config.json from legacy larp.exe -> vodka.exe if applicable.
    if installed_vodka_exe {
        if let Ok(mut cfg) = Config::load(base) {
            if crate::config::migrate_core_exe(&mut cfg.paths, Some(&install_dir)) {
                let _ = cfg.save(base);
            }
        }
        // Best-effort cleanup of stale larp.exe when vodka.exe is now installed alongside it.
        let legacy = install_dir.join("larp.exe");
        if legacy.is_file() && install_dir.join("vodka.exe").is_file() {
            let _ = fs::remove_file(&legacy);
        }
    }

    let mut relaunch_target = current_exe.clone();
    if let Some(new_launcher) = launcher_bytes {
        self_replace_executable(&current_exe, &new_launcher)?;
        let canonical_launcher = install_dir.join(LAUNCHER_EXE);
        if canonical_launcher != current_exe {
            let _ = write_atomic_file(&canonical_launcher, &new_launcher);
            relaunch_target = canonical_launcher;
        }
    }

    emit_progress(
        app,
        "restarting",
        format!("Updated to v{} — restarting {}…", info.latest_version, product(&info.edition)),
        0,
        None,
    );

    process::command(&relaunch_target)
        .spawn()
        .with_context(|| format!("Relaunching {}", relaunch_target.display()))?;
    app.exit(0);
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    #[test]
    fn semver_ordering_handles_v_prefix_and_prereleases() {
        assert!(is_newer("0.1.1", "0.2.0"));
        assert!(is_newer("0.1.1", "v0.2.0"));
        assert!(is_newer("0.2.9", "0.2.10"));
        assert!(is_newer("0.2.0-beta.1", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("0.2.0", "0.2.0-rc.1"));
        assert!(!is_newer("0.2.0", "not-a-version"));
    }

    #[test]
    fn manifest_prune_removes_only_old_package_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join(SHADER_DIR)).unwrap();
        fs::write(root.join(SHADER_DIR).join("new.compute.dxil"), b"N").unwrap();
        fs::write(root.join(SHADER_DIR).join("old.compute.dxil"), b"O").unwrap();
        fs::create_dir_all(root.join("fsr")).unwrap();
        fs::write(root.join("fsr/old-but-shared.dll"), b"S").unwrap();
        fs::write(root.join("launcher-config.json"), b"{}").unwrap();
        let keep: std::collections::HashSet<String> =
            [format!("{SHADER_DIR}/NEW.compute.dxil"), "vodka.exe".to_owned()].iter().map(|k| key(Path::new(k))).collect();
        assert_eq!(prune_owned(root, &keep), 1);
        assert!(root.join(SHADER_DIR).join("new.compute.dxil").exists());
        assert!(!root.join(SHADER_DIR).join("old.compute.dxil").exists());
        assert!(root.join("fsr/old-but-shared.dll").exists());
        assert!(root.join("launcher-config.json").exists());
        // A manifest that names nothing in a folder leaves that folder alone.
        fs::write(root.join(SHADER_DIR).join("other.compute.dxil"), b"X").unwrap();
        let none: std::collections::HashSet<String> = ["vodka.exe".to_owned()].into_iter().collect();
        assert_eq!(prune_owned(root, &none), 0);
    }

    #[test]
    fn the_release_for_this_pc_takes_the_latest_ones_place() {
        let rule = |version: &str| crate::compat::Rule {
            version: version.into(),
            why_pt: "motivo".into(),
            why_en: "reason".into(),
            ..Default::default()
        };
        let latest = || Ok(release_by_tag("99.0.28"));
        let same = recommend(latest(), Some(rule(""))).unwrap();
        assert_eq!((same.latest_version.as_str(), same.recommended, same.downgrade), ("99.0.28", true, false));
        assert_eq!(same.why_en, "reason");
        let older = recommend(latest(), Some(rule("0.1.28"))).unwrap();
        assert_eq!(older.latest_version, "0.1.28");
        assert!(older.downgrade && older.update_available, "offered, installed when asked");
        assert_eq!(older.asset_url.as_deref(), Some("https://github.com/lyrio4148-code/Sherex-AMD/releases/download/0.1.28/Sherex-AMD-0.1.28-win64.zip"));
        let offline = recommend(Err(anyhow!("offline")), Some(rule("0.1.28"))).unwrap();
        assert_eq!(offline.latest_version, "0.1.28");
        assert!(recommend(Err(anyhow!("offline")), Some(rule(""))).is_err());
        assert!(recommend(latest(), Some(rule("not a version"))).is_err());
        assert!(!recommend(latest(), None).unwrap().recommended);
    }

    #[test]
    fn editions_have_their_own_tags_and_packages() {
        assert_eq!(edition_of_tag("rdna-1.8.28"), "rdna");
        assert_eq!(edition_of_tag("1.8.28"), "amd");
        assert_eq!(version_of_tag("rdna-1.8.28"), "1.8.28");
        assert_eq!(version_of_tag("v1.8.28"), "1.8.28");
        let rdna = release_by_tag("rdna-1.8.28");
        assert_eq!(rdna.edition, "rdna");
        assert_eq!(
            rdna.asset_url.as_deref(),
            Some("https://github.com/lyrio4148-code/Sherex-AMD/releases/download/rdna-1.8.28/Sherex-RDNA-1.8.28-win64.zip")
        );
        assert!(is_release_asset("Sherex-RDNA-1.8.28-win64.zip"));
        assert_eq!(allowed_release_entry("Sherex-RDNA-1.8.28/vodka.exe"), Some(PathBuf::from("vodka.exe")));
    }

    #[test]
    fn the_list_keeps_both_editions_and_test_releases_newest_first() {
        let asset = |name: &str| GitHubAsset { name: name.into(), browser_download_url: format!("https://github.com/x/{name}"), size: 1 };
        let release = |tag: &str, pre: bool, assets: Vec<GitHubAsset>| GitHubRelease {
            tag_name: tag.into(),
            prerelease: pre,
            draft: false,
            published_at: None,
            name: String::new(),
            body: String::new(),
            html_url: String::new(),
            assets,
        };
        let list = entries(vec![
            release("1.6.28", false, vec![asset("Sherex-AMD-1.6.28-win64.zip"), asset("SHA256SUMS.txt")]),
            release("1.8.28", true, vec![asset("Sherex-AMD-1.8.28-win64.zip")]),
            release("rdna-1.8.28", true, vec![asset("Sherex-RDNA-1.8.28-win64.zip")]),
            release("1.7.28", false, vec![asset("notes.txt")]),
        ]);
        let tags: Vec<&str> = list.iter().map(|r| r.tag.as_str()).collect();
        assert_eq!(tags, ["1.8.28", "rdna-1.8.28", "1.6.28"]);
        assert!(list[0].prerelease && list[1].edition == "rdna");
        assert!(list[2].checksums_url.is_some());
    }

    #[test]
    fn the_release_feed_gives_entries_without_the_api() {
        let xml = concat!(
            "<feed><entry><id>1</id><updated>2026-12-11T07:00:00Z</updated>",
            "<link rel=\"alternate\" type=\"text/html\" href=\"https://github.com/lyrio4148-code/Sherex-AMD/releases/tag/1.10.28\"/>",
            "<title>Sherex AMD 1.10.28 (base VODKA 0.5.5)</title>",
            "<content type=\"html\">&lt;h2&gt;Consertos&lt;/h2&gt;&lt;ul&gt;&lt;li&gt;Crash &amp;amp; mem&lt;/li&gt;&lt;/ul&gt;</content></entry>",
            "<entry><updated>2026-12-11T07:10:00Z</updated>",
            "<link rel=\"alternate\" type=\"text/html\" href=\"https://github.com/lyrio4148-code/Sherex-AMD/releases/tag/rdna-1.10.28\"/>",
            "<title>Sherex RDNA 1.10.28 (teste, base VODKA 0.5.5)</title></entry></feed>"
        );
        let list = feed_entries(xml);
        assert_eq!(list.len(), 2);
        let amd = list.iter().find(|e| e.edition == "amd").unwrap();
        assert_eq!(amd.version, "1.10.28");
        assert!(!amd.prerelease);
        assert!(amd.asset_url.ends_with("/releases/download/1.10.28/Sherex-AMD-1.10.28-win64.zip"));
        assert_eq!(amd.notes, "Consertos\n- Crash & mem");
        let rdna = list.iter().find(|e| e.edition == "rdna").unwrap();
        assert!(rdna.prerelease);
        assert!(rdna.asset_url.ends_with("/releases/download/rdna-1.10.28/Sherex-RDNA-1.10.28-win64.zip"));
    }

    #[test]
    fn older_amd_cards_are_told_apart() {
        for old in ["AMD Radeon RX 580 2048SP", "Radeon RX 5700 XT", "AMD Radeon RX 5500 XT", "Radeon RX Vega 56", "AMD Radeon RX 470"] {
            assert!(older_amd(old), "{old}");
        }
        for new in ["AMD Radeon RX 6600", "AMD Radeon RX 6750 XT", "AMD Radeon RX 9070 XT", "NVIDIA GeForce RTX 3060", "AMD Radeon RX 7600"] {
            assert!(!older_amd(new), "{new}");
        }
    }

    #[test]
    fn reads_the_tag_from_the_release_redirect() {
        assert_eq!(
            tag_from_release_url("https://github.com/lyrio4148-code/Sherex-AMD/releases/tag/1.2.28").as_deref(),
            Some("1.2.28")
        );
        assert_eq!(tag_from_release_url("https://github.com/x/y/releases/tag/v1.3.0?x=1").as_deref(), Some("v1.3.0"));
        assert_eq!(tag_from_release_url("https://github.com/x/y/releases"), None);
        assert_eq!(tag_from_release_url("https://github.com/x/y/releases/tag/a%20b"), None);
    }

    /// Network, with no API: `cargo test -- --ignored release_page_redirect_is_usable`.
    #[test]
    #[ignore]
    fn release_page_redirect_is_usable() {
        let info = check_by_redirect().expect("the release page redirects");
        println!("latest v{} {:?} {:?}", info.latest_version, info.asset_url, info.checksums_url);
        assert!(info.asset_url.as_deref().is_some_and(allowed_update_url));
    }

    #[test]
    fn sherex_versions_order() {
        // The old 0.1.x / 0.28 numbering is below the 1.2.x one.
        assert!(is_newer("0.1.28", "1.2.28"));
        assert!(is_newer("1.2.28", "1.2.29"));
        assert!(!is_newer("1.2.28", "0.1.28"));
        assert!(!is_newer("1.2.28", "0.28"));
    }

    #[test]
    fn finds_the_sherex_zip_and_its_checksum() {
        assert!(is_release_asset("Sherex-AMD-1.2.28-win64.zip"));
        assert!(is_release_asset("sherex-amd-1.3.0-win64.zip"));
        assert!(!is_release_asset("vodka-win64.zip"));
        assert!(!is_release_asset("SHA256SUMS.txt"));
        // The by-hand update zip is never taken for the full package.
        assert!(!is_release_asset("Sherex-AMD-1.2.28-update.zip"));
        assert!(!is_release_asset("Sherex-AMD-1.2.28-update-win64.zip"));
        let hash = "d9a1cc1b8aee1407420aa2c38b6b8f5e163d7f19919a6bb43a646b1280ee9a12";
        let text = format!("{hash}  Sherex-AMD-1.2.28-win64.zip\n");
        assert_eq!(parse_checksum(&text, "Sherex-AMD-1.2.28-win64.zip").as_deref(), Some(hash));
        assert_eq!(parse_checksum(&text, "Sherex-AMD-1.2.27-win64.zip"), None);
    }

    #[test]
    fn sherex_zip_updates_program_files_and_keeps_settings() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // What a player's install holds besides the program.
        fs::write(root.join("launcher-config.json"), b"{\"mine\":true}").unwrap();
        fs::write(root.join("jogo.txt"), b"D:\\Jogo\n").unwrap();
        fs::create_dir_all(root.join("logs")).unwrap();
        fs::write(root.join("logs/launcher.log"), b"old log").unwrap();
        fs::create_dir_all(root.join("webview")).unwrap();
        fs::write(root.join("webview/Cookies"), b"web").unwrap();
        fs::create_dir_all(root.join(SHADER_DIR)).unwrap();
        fs::write(root.join(SHADER_DIR).join("retired.compute.dxil"), b"OLD").unwrap();
        // An older version's licence, and files the player or the Runtimes page put in the
        // folders the package shares.
        fs::create_dir_all(root.join("licencas")).unwrap();
        fs::write(root.join("licencas/VODKA-0.5.0-GPL-3.0-LICENSE.txt"), b"OLD").unwrap();
        fs::create_dir_all(root.join("D3D12")).unwrap();
        fs::write(root.join("D3D12/extra.dll"), b"MINE").unwrap();
        fs::create_dir_all(root.join("xess")).unwrap();
        fs::write(root.join("xess/libxess.dll"), b"MINE").unwrap();

        let zip_path = root.join("release.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            let top = "Sherex-AMD-1.2.29/";
            for (name, body) in [
                ("vodka.exe", "NEW-CORE"),
                ("sherex-launcher.exe", "NEW-LAUNCHER"),
                ("LEIA-ME.txt", "LEIA"),
                ("shader-replace-amd-wide/0123456789abcdef.compute.dxil", "SHADER"),
                ("D3D12/D3D12Core.dll", "AGILITY"),
                ("fsr/amd_fidelityfx_loader_dx12.dll", "FSR"),
                ("licencas/LICENSE.txt", "GPL"),
                // Never taken from a release:
                ("launcher-config.json", "OVERWRITE"),
                ("logs/launcher.log", "OVERWRITE"),
                ("webview/Cookies", "OVERWRITE"),
                ("jogo.txt", "OVERWRITE"),
                ("data/7952987A/settings.ini", "OVERWRITE"),
                ("../escape.txt", "NOPE"),
            ] {
                zw.start_file(format!("{top}{name}"), opts).unwrap();
                zw.write_all(body.as_bytes()).unwrap();
            }
            zw.finish().unwrap();
        }

        let (launcher, installed_vodka) = apply_archive(File::open(&zip_path).unwrap(), root).unwrap();
        assert!(installed_vodka);
        assert_eq!(launcher.as_deref(), Some(b"NEW-LAUNCHER".as_slice()));
        assert_eq!(fs::read(root.join("vodka.exe")).unwrap(), b"NEW-CORE");
        assert_eq!(fs::read(root.join("LEIA-ME.txt")).unwrap(), b"LEIA");
        assert_eq!(fs::read(root.join("D3D12/D3D12Core.dll")).unwrap(), b"AGILITY");
        assert_eq!(fs::read(root.join("fsr/amd_fidelityfx_loader_dx12.dll")).unwrap(), b"FSR");
        assert_eq!(fs::read(root.join(SHADER_DIR).join("0123456789abcdef.compute.dxil")).unwrap(), b"SHADER");
        // A shader and a licence the release no longer ships are removed (old files replaced).
        assert!(!root.join(SHADER_DIR).join("retired.compute.dxil").exists());
        assert!(!root.join("licencas/VODKA-0.5.0-GPL-3.0-LICENSE.txt").exists());
        assert_eq!(fs::read(root.join("licencas/LICENSE.txt")).unwrap(), b"GPL");
        // Folders shared with the Runtimes page and the player keep their extra files.
        assert_eq!(fs::read(root.join("D3D12/extra.dll")).unwrap(), b"MINE");
        assert_eq!(fs::read(root.join("xess/libxess.dll")).unwrap(), b"MINE");
        // The player's settings, logs and browser data are untouched.
        assert_eq!(fs::read(root.join("launcher-config.json")).unwrap(), b"{\"mine\":true}");
        assert_eq!(fs::read(root.join("jogo.txt")).unwrap(), b"D:\\Jogo\n");
        assert_eq!(fs::read(root.join("logs/launcher.log")).unwrap(), b"old log");
        assert_eq!(fs::read(root.join("webview/Cookies")).unwrap(), b"web");
        assert!(!root.join("data").exists());
        // Nothing went into a nested release folder or outside the install.
        assert!(!root.join("Sherex-AMD-1.2.29").exists());
        assert!(!root.parent().unwrap().join("escape.txt").exists());
    }

    #[test]
    fn allowed_github_hosts_rejects_untrusted_urls() {
        assert!(allowed_update_url(
            "https://github.com/lyrio4148-code/Sherex-AMD/releases/download/1.2.28/Sherex-AMD-1.2.28-win64.zip"
        ));
        assert!(allowed_update_url("https://objects.githubusercontent.com/abc/Sherex-AMD-1.2.28-win64.zip"));
        assert!(!allowed_update_url("http://github.com/lyrio4148-code/Sherex-AMD"));
        assert!(!allowed_update_url("https://evil.example.com/Sherex-AMD-1.2.28-win64.zip"));
    }

    /// A real release zip (`SHEREX_ZIP=<path> cargo test -- --ignored real_release_zip_applies`):
    /// every program file lands at the install's root, nothing else is written.
    #[test]
    #[ignore]
    fn real_release_zip_applies() {
        let zip = std::env::var("SHEREX_ZIP").expect("SHEREX_ZIP names a release zip");
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("launcher-config.json"), b"{}").unwrap();
        let (launcher, vodka) = apply_archive(File::open(&zip).unwrap(), dir.path()).unwrap();
        assert!(vodka && launcher.is_some());
        for must in ["vodka.exe", "LEIA-ME.txt", "D3D12/D3D12Core.dll", "fsr/amd_fidelityfx_loader_dx12.dll"] {
            assert!(dir.path().join(must).is_file(), "{must} missing");
        }
        assert!(fs::read_dir(dir.path().join(SHADER_DIR)).unwrap().count() > 100);
        assert_eq!(fs::read(dir.path().join("launcher-config.json")).unwrap(), b"{}");
        let tops: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        println!("{tops:?}");
        assert!(!tops.iter().any(|t| t.to_string_lossy().to_ascii_lowercase().starts_with("sherex-amd")));
    }

    /// A real release zip over a copy of a real older install
    /// (`SHEREX_ZIP=<zip> SHEREX_OLD=<install> cargo test -- --ignored real_update_over_old_install`):
    /// the older version's own files that the new one does not ship go, the player's stay.
    #[test]
    #[ignore]
    fn real_update_over_old_install() {
        let zip = std::env::var("SHEREX_ZIP").expect("SHEREX_ZIP names a release zip");
        let old = PathBuf::from(std::env::var("SHEREX_OLD").expect("SHEREX_OLD names an older install"));
        let dir = tempfile::tempdir().unwrap();
        let mut stack = vec![old.clone()];
        while let Some(folder) = stack.pop() {
            for entry in fs::read_dir(&folder).unwrap().flatten() {
                let path = entry.path();
                let to = dir.path().join(path.strip_prefix(&old).unwrap());
                if path.is_dir() {
                    fs::create_dir_all(&to).unwrap();
                    stack.push(path);
                } else {
                    fs::copy(&path, &to).unwrap();
                }
            }
        }
        fs::write(dir.path().join("launcher-config.json"), b"{\"mine\":1}").unwrap();
        let before: Vec<String> = fs::read_dir(dir.path().join("licencas")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        apply_archive(File::open(&zip).unwrap(), dir.path()).unwrap();
        let after: Vec<String> = fs::read_dir(dir.path().join("licencas")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        println!("licencas antes {before:?}\nlicencas depois {after:?}");
        let manifest = fs::read_to_string(dir.path().join(MANIFEST)).unwrap();
        for line in manifest.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            assert!(dir.path().join(line).is_file(), "{line} missing after the update");
        }
        for owned in OWNED_DIRS {
            for entry in fs::read_dir(dir.path().join(owned)).unwrap().flatten() {
                let rel = format!("{owned}/{}", entry.file_name().to_string_lossy());
                assert!(manifest.lines().any(|l| l.eq_ignore_ascii_case(&rel)), "{rel}: an older version's file left behind");
            }
        }
        assert_eq!(fs::read(dir.path().join("launcher-config.json")).unwrap(), b"{\"mine\":1}");
    }

    /// Network: `cargo test -- --ignored github_release_is_usable`.
    #[test]
    #[ignore]
    fn github_release_is_usable() {
        let info = check_source(Source::GitHub).expect("GitHub answers");
        assert!(info.asset_url.as_deref().is_some_and(allowed_update_url));
        assert!(info.checksums_url.as_deref().is_some_and(allowed_update_url));
        println!("latest v{} {:?} (update: {})", info.latest_version, info.asset_name, info.update_available);
    }
}
