//! Looks for a newer WinClean on GitHub and installs it when the user asks.
//!
//! This is the only code that talks to the network. It makes two kinds of
//! request, both over HTTPS: "which is the latest release?" and "give me that
//! installer". Nothing about the PC or the user goes in them. The UI cannot
//! choose any address: it only says "look" or "install".

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// `owner/name` of the repository that built this copy. GitHub Actions sets it,
/// so a fork updates from its own releases and a local build does not update.
const REPOSITORY: Option<&str> = option_env!("GITHUB_REPOSITORY");
const INSTALLER: &str = "WinClean-Setup.exe";
/// Name on disk while it runs.
const SAVED_AS: &str = "WinClean-Update.exe";
/// Far above the real sizes; just so that a bad answer cannot fill the memory.
const MAX_ANSWER: usize = 1024 * 1024;
const MAX_INSTALLER: usize = 100 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Check {
    UpToDate,
    Available {
        version: String,
    },
    /// No connection, or GitHub gave no usable answer.
    Failed,
    /// Built by hand: it does not know where to look.
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateProblem {
    NotAdmin,
    /// There is nothing newer after all.
    NothingNew,
    DownloadFailed,
    /// What arrived is not what GitHub says it published.
    WrongFile,
    /// Could not save or open the installer.
    StartFailed,
}

pub type Version = (u32, u32, u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub sha256: String,
}

/// Only plain `1.2.3`, so nothing else from the answer ends up in an address.
fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(|part| {
        let plain = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| part.parse().ok()).flatten()
    });
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

fn version_text((major, minor, patch): Version) -> String {
    format!("{major}.{minor}.{patch}")
}

/// Reads GitHub's answer. `None` unless it has everything needed to install.
fn parse_release(answer: &[u8]) -> Option<Release> {
    #[derive(Deserialize)]
    struct Answer {
        tag_name: String,
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        digest: Option<String>,
    }

    let answer: Answer = serde_json::from_slice(answer).ok()?;
    let version = parse_version(answer.tag_name.strip_prefix('v')?)?;
    let installer = answer.assets.into_iter().find(|a| a.name == INSTALLER)?;
    let sha256 = installer.digest?.strip_prefix("sha256:")?.to_lowercase();
    let valid = sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then_some(Release { version, sha256 })
}

fn installer_path(repository: &str, version: Version) -> String {
    let version = version_text(version);
    format!("/{repository}/releases/download/v{version}/{INSTALLER}")
}

/// `which` is `latest` or `tags/v1.2.3`.
pub fn release(repository: &str, which: &str) -> Option<Release> {
    let path = format!("/repos/{repository}/releases/{which}");
    parse_release(&get("api.github.com", &path, MAX_ANSWER)?)
}

/// Pre-releases are never offered: that is GitHub's rule for "latest".
fn latest(repository: &str) -> Option<Release> {
    release(repository, "latest")
}

fn is_newer(release: &Release, current: &str) -> bool {
    parse_version(current).is_some_and(|current| release.version > current)
}

pub fn check(current: &str) -> Check {
    let Some(repository) = REPOSITORY else {
        return Check::Unsupported;
    };
    match latest(repository) {
        Some(release) if is_newer(&release, current) => Check::Available {
            version: version_text(release.version),
        },
        Some(_) => Check::UpToDate,
        None => Check::Failed,
    }
}

/// Downloads the latest installer, checks it and opens it. After `Ok` WinClean
/// must close: the installer replaces it and opens the new one.
pub fn install(current: &str) -> Result<(), UpdateProblem> {
    let repository = REPOSITORY.ok_or(UpdateProblem::NothingNew)?;
    let release = latest(repository).ok_or(UpdateProblem::DownloadFailed)?;
    if !is_newer(&release, current) {
        return Err(UpdateProblem::NothingNew);
    }
    let path = installer_path(repository, release.version);
    let installer = download(&path, &release.sha256)?;
    start(&installer).ok_or(UpdateProblem::StartFailed)
}

/// Only returns a file with exactly the expected fingerprint.
pub fn download(path: &str, sha256: &str) -> Result<Vec<u8>, UpdateProblem> {
    let file = get("github.com", path, MAX_INSTALLER).ok_or(UpdateProblem::DownloadFailed)?;
    if fingerprint(&file).as_deref() == Some(sha256) {
        Ok(file)
    } else {
        Err(UpdateProblem::WrongFile)
    }
}

/// Next to WinClean itself. In Program Files only an administrator can write,
/// so nobody can swap the installer between checking it and opening it.
fn saved_installer() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(SAVED_AS))
}

/// `/S` asks nothing, `/UPDATE` keeps shortcuts and `/R` opens WinClean again at
/// the end. CI runs the installer with these same options.
fn start(installer: &[u8]) -> Option<()> {
    let path = saved_installer()?;
    std::fs::write(&path, installer).ok()?;
    let started = std::process::Command::new(&path)
        .args(["/S", "/UPDATE", "/R"])
        .spawn();
    if started.is_err() {
        let _ = std::fs::remove_file(&path);
    }
    started.ok().map(drop)
}

/// Deletes the installer of the last update, which may still be closing.
pub fn forget_installer() {
    let Some(path) = saved_installer().filter(|path| path.exists()) else {
        return;
    };
    std::thread::spawn(move || {
        for _ in 0..30 {
            if std::fs::remove_file(&path).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}

/// SHA-256 as lower-case hexadecimal, worked out by Windows.
#[cfg(windows)]
fn fingerprint(data: &[u8]) -> Option<String> {
    use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

    let mut hash = [0u8; 32];
    // SAFETY: both slices are live, and the output has the size of SHA-256.
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut hash) }
        .ok()
        .ok()?;
    Some(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(not(windows))]
fn fingerprint(_data: &[u8]) -> Option<String> {
    None
}

/// Closes the WinHTTP handle when dropped.
#[cfg(windows)]
struct Handle(*mut core::ffi::c_void);

#[cfg(windows)]
impl Handle {
    fn new(handle: *mut core::ffi::c_void) -> Option<Self> {
        (!handle.is_null()).then_some(Self(handle))
    }
}

#[cfg(windows)]
impl Drop for Handle {
    fn drop(&mut self) {
        use windows::Win32::Networking::WinHttp::WinHttpCloseHandle;
        // SAFETY: `self` owns the handle, so it is closed exactly once.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Body of an HTTPS page, or `None` if anything at all goes wrong. Windows
/// checks the certificate, uses the proxy of the PC and never follows a
/// redirect from HTTPS to HTTP.
#[cfg(windows)]
fn get(host: &str, path: &str, max: usize) -> Option<Vec<u8>> {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Networking::WinHttp::{
        WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_QUERY_STATUS_CODE,
    };

    const HTTPS: u16 = 443;
    const TIMEOUT_MS: i32 = 15_000;
    let (host, path) = (HSTRING::from(host), HSTRING::from(path));

    // SAFETY: every string and buffer outlives its call, the handles close in
    // reverse order, and no call is asynchronous.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("WinClean"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS).ok()?;
        let connection = Handle::new(WinHttpConnect(session.0, &host, HTTPS, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;

        let mut status = 0u32;
        let mut size = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .ok()?;
        if status != 200 {
            return None;
        }

        let mut body = Vec::new();
        let mut chunk = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut read,
            )
            .ok()?;
            if read == 0 {
                return Some(body);
            }
            body.extend_from_slice(&chunk[..read as usize]);
            if body.len() > max {
                return None;
            }
        }
    }
}

#[cfg(not(windows))]
fn get(_host: &str, _path: &str, _max: usize) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "f6d5e245e06aa99653c7c88709e78cda8fd68f499220b1d7d7fa40a069531174";

    fn answer(tag: &str, file: &str, digest: &str) -> Vec<u8> {
        serde_json::json!({
            "tag_name": tag,
            "html_url": "https://example.com/ignored",
            "assets": [
                { "name": "other.txt", "digest": null },
                { "name": file, "digest": digest, "browser_download_url": "https://example.com" },
            ],
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn reads_what_github_answers() {
        let release = parse_release(&answer("v0.3.0", INSTALLER, &format!("sha256:{HASH}")));
        assert_eq!(
            release,
            Some(Release {
                version: (0, 3, 0),
                sha256: HASH.to_owned()
            })
        );
    }

    #[test]
    fn an_incomplete_or_odd_answer_is_never_an_update() {
        let good = format!("sha256:{HASH}");
        for bad in [
            answer("0.3.0", INSTALLER, &good),
            answer("v0.3.0-beta", INSTALLER, &good),
            answer("v0.3.0/../../other", INSTALLER, &good),
            answer("v0.3.0", "Other.exe", &good),
            answer("v0.3.0", INSTALLER, "sha256:abc"),
            answer("v0.3.0", INSTALLER, &format!("md5:{HASH}")),
            b"{}".to_vec(),
            b"<html>".to_vec(),
        ] {
            assert_eq!(parse_release(&bad), None);
        }
        let no_digest = br#"{"tag_name":"v0.3.0","assets":[{"name":"WinClean-Setup.exe"}]}"#;
        assert_eq!(parse_release(no_digest), None);
    }

    #[test]
    fn versions_compare_as_numbers_and_never_go_back() {
        let release = |version| Release {
            version,
            sha256: HASH.to_owned(),
        };
        assert!(is_newer(&release((0, 10, 0)), "0.9.9"));
        assert!(is_newer(&release((1, 0, 0)), "0.9.9"));
        assert!(!is_newer(&release((0, 2, 0)), "0.2.0"));
        assert!(!is_newer(&release((0, 1, 9)), "0.2.0"));
        for odd in ["", "1", "1.2", "1.2.3.4", "+1.2.3", "1.2.x", "1..3"] {
            assert_eq!(parse_version(odd), None, "{odd}");
        }
    }

    #[test]
    fn the_version_of_this_copy_can_be_compared() {
        assert!(parse_version(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn the_address_is_always_a_release_of_the_same_repository() {
        assert_eq!(
            installer_path("someone/WinClean", (0, 3, 0)),
            "/someone/WinClean/releases/download/v0.3.0/WinClean-Setup.exe"
        );
    }

    #[test]
    #[cfg(windows)]
    fn fingerprints_are_sha256() {
        assert_eq!(
            fingerprint(b"abc").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
    }
}
