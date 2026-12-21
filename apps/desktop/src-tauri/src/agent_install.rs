use futures_util::StreamExt;
use reqwest::header::{ACCEPT, USER_AGENT};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

const REPOSITORY: &str = "worlddelights/merka.cloud";
const MAX_AGENT_BYTES: u64 = 1_073_741_824;
const MAX_INSTALLED_RECORD_BYTES: u64 = 16_384;

#[derive(Default)]
pub struct InstallState {
    in_progress: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCoreRelease {
    version: String,
    channel: String,
    asset_name: String,
    release_url: String,
}

struct ReleaseAsset {
    info: AgentCoreRelease,
    download_url: String,
    size: u64,
    sha256: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallProgress {
    phase: &'static str,
    downloaded_bytes: u64,
    total_bytes: u64,
    progress: u8,
}

struct InstallGuard<'a>(&'a AtomicBool);

impl Drop for InstallGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn home_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .home_dir()
        .map_err(|error| format!("Could not find this user's home folder: {error}"))
}

fn agent_core_path(app: &AppHandle) -> Result<PathBuf, String> {
    let executable = if cfg!(target_os = "windows") {
        "agent-core.exe"
    } else {
        "agent-core"
    };

    Ok(home_dir(app)?
        .join("merka")
        .join("services")
        .join("bin")
        .join(executable))
}

fn agent_file_exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() && metadata.len() > 0 => Ok(true),
        Ok(metadata) if metadata.file_type().is_file() => {
            Err("The existing agent-core file is empty and needs repair.".into())
        }
        Ok(_) => Err("The agent-core install path is occupied by a non-file.".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!(
            "Could not inspect the agent-core install path: {error}"
        )),
    }
}

#[cfg(unix)]
fn is_agent_executable(_path: &Path, metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_agent_executable(path: &Path, _metadata: &fs::Metadata) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

fn sha256_file(path: &Path, expected_size: u64) -> Result<String, String> {
    let mut file = fs::File::open(path)
        .map_err(|error| format!("Could not read the installed agent-core file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut size = 0u64;

    loop {
        let bytes_read = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not verify the installed agent-core file: {error}"))?;
        if bytes_read == 0 {
            break;
        }
        size = size
            .checked_add(bytes_read as u64)
            .filter(|size| *size <= MAX_AGENT_BYTES)
            .ok_or_else(|| "The installed agent-core file is larger than expected.".to_owned())?;
        hasher.update(&buffer[..bytes_read]);
    }

    if size != expected_size {
        return Err("The installed agent-core file changed during verification.".into());
    }

    Ok(format!("{:x}", hasher.finalize()))
}

fn is_agent_installed(path: &Path, installed_record_path: &Path) -> Result<bool, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() && metadata.len() > 0 => metadata,
        Ok(metadata) if metadata.file_type().is_file() => {
            return Err("The existing agent-core file is empty and needs repair.".into())
        }
        Ok(_) => return Err("The agent-core install path is occupied by a non-file.".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!(
                "Could not inspect the agent-core install path: {error}"
            ))
        }
    };

    if metadata.len() > MAX_AGENT_BYTES {
        return Err("The installed agent-core file is larger than expected.".into());
    }
    if !is_agent_executable(path, &metadata) {
        return Err("The existing agent-core file is not executable and needs repair.".into());
    }

    let record_metadata = fs::symlink_metadata(installed_record_path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            "The installed agent record is missing and needs repair.".to_owned()
        } else {
            format!("Could not inspect the installed agent record: {error}")
        }
    })?;
    if !record_metadata.file_type().is_file()
        || record_metadata.len() == 0
        || record_metadata.len() > MAX_INSTALLED_RECORD_BYTES
    {
        return Err("The installed agent record is invalid and needs repair.".into());
    }

    let record_bytes = fs::read(installed_record_path)
        .map_err(|error| format!("Could not read the installed agent record: {error}"))?;
    let record: Value = serde_json::from_slice(&record_bytes)
        .map_err(|error| format!("The installed agent record is invalid: {error}"))?;
    let agent = record
        .get("agentCore")
        .ok_or_else(|| "The installed agent record is missing agent-core details.".to_owned())?;
    let version = agent
        .get("version")
        .and_then(Value::as_str)
        .and_then(|version| semver_tag(version).filter(|parsed| parsed == version))
        .ok_or_else(|| "The installed agent record has an invalid version.".to_owned())?;
    let expected_asset_name = target_asset_name(&version)?;
    if agent.get("assetName").and_then(Value::as_str) != Some(expected_asset_name.as_str()) {
        return Err("The installed agent record names an unexpected release artifact.".into());
    }

    let expected_digest = agent
        .get("sha256")
        .and_then(Value::as_str)
        .filter(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| "The installed agent record has an invalid SHA-256 digest.".to_owned())?;
    if sha256_file(path, metadata.len())? != expected_digest {
        return Err("The installed agent-core file does not match its recorded SHA-256 digest and needs repair.".into());
    }

    Ok(true)
}

fn agent_core_is_installed_for_app(app: &AppHandle) -> Result<bool, String> {
    let home = home_dir(app)?;
    let merka_dir = home.join("merka");
    let services_dir = merka_dir.join("services");
    let binary_dir = services_dir.join("bin");
    for path in [&merka_dir, &services_dir, &binary_dir] {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(_) => {
                return Err(format!(
                    "The Merka install path is not a regular folder: {}",
                    path.display()
                ))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => {
                return Err(format!(
                    "Could not inspect the Merka install folder {}: {error}",
                    path.display()
                ))
            }
        }
    }

    is_agent_installed(&agent_core_path(app)?, &services_dir.join("installed.json"))
}

#[tauri::command]
pub fn agent_core_is_installed(app: AppHandle) -> Result<bool, String> {
    agent_core_is_installed_for_app(&app)
}

fn semver_tag(tag: &str) -> Option<String> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    let mut sections = version.split('-');
    let core = sections.next()?;
    let prerelease = sections.next();

    if sections.next().is_some() {
        return None;
    }

    let numeric_parts: Vec<&str> = core.split('.').collect();
    if numeric_parts.len() != 3 || !numeric_parts.iter().all(|part| is_semver_number(part)) {
        return None;
    }

    if let Some(prerelease) = prerelease {
        if prerelease.is_empty() || !prerelease.split('.').all(|part| is_semver_number(part)) {
            return None;
        }
    }

    Some(version.to_owned())
}

fn is_semver_number(part: &str) -> bool {
    !part.is_empty()
        && part.bytes().all(|byte| byte.is_ascii_digit())
        && (part == "0" || !part.starts_with('0'))
}

fn target_asset_name(version: &str) -> Result<String, String> {
    let architecture =
        match (cfg!(target_os = "windows"), std::env::consts::ARCH) {
            (true, "x86_64") => "x64",
            (true, "aarch64") => "arm64",
            (false, "aarch64") if cfg!(target_os = "macos") => "arm64",
            (false, _) if cfg!(target_os = "macos") => {
                return Err("Only Apple Silicon Macs are currently supported.".into())
            }
            _ => return Err(
                "First-time installation is currently supported on Windows and Apple Silicon Macs."
                    .into(),
            ),
        };
    let platform = if cfg!(target_os = "windows") {
        "windows"
    } else {
        "macos"
    };
    let extension = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };

    Ok(format!(
        "agent-core-{version}-{platform}-{architecture}{extension}"
    ))
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("Merka-Desktop/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            let trusted_host = url.host_str().is_some_and(|host| {
                host == "github.com" || host.ends_with(".githubusercontent.com")
            });

            if url.scheme() == "https" && trusted_host && attempt.previous().len() < 5 {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|error| format!("Could not prepare a secure GitHub connection: {error}"))
}

async fn find_agent_core_release(expected_version: Option<&str>) -> Result<ReleaseAsset, String> {
    let client = client()?;
    let response = client
        .get(format!(
            "https://api.github.com/repos/{REPOSITORY}/releases?per_page=100"
        ))
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| format!("Could not reach GitHub Releases: {error}"))?
        .error_for_status()
        .map_err(|error| format!("GitHub Releases returned an error: {error}"))?;
    let releases: Value = response
        .json()
        .await
        .map_err(|error| format!("Could not read the GitHub release list: {error}"))?;
    let releases = releases
        .as_array()
        .ok_or_else(|| "GitHub returned an unexpected release list.".to_owned())?;

    let expected_for_platform = target_asset_name("placeholder")?;
    for release in releases
        .iter()
        .filter(|release| release.get("draft").and_then(Value::as_bool) == Some(false))
    {
        let tag = release
            .get("tag_name")
            .and_then(Value::as_str)
            .ok_or_else(|| "A GitHub release is missing its version tag.".to_owned())?;
        let version = semver_tag(tag).ok_or_else(|| {
            format!("GitHub release tag {tag} is not a supported SemVer version.")
        })?;
        if expected_version.is_some_and(|expected| expected != version) {
            continue;
        }
        let asset_name = expected_for_platform.replacen("placeholder", &version, 1);
        let assets = release
            .get("assets")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("GitHub release {tag} has no asset list."))?;
        let Some(asset) = assets
            .iter()
            .find(|asset| asset.get("name").and_then(Value::as_str) == Some(asset_name.as_str()))
        else {
            continue;
        };

        let digest = asset
            .get("digest")
            .and_then(Value::as_str)
            .and_then(|value| value.strip_prefix("sha256:"))
            .ok_or_else(|| format!("GitHub has not published a SHA-256 digest for {asset_name}."))?
            .to_ascii_lowercase();
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(format!(
                "GitHub returned an invalid SHA-256 digest for {asset_name}."
            ));
        }

        let size = asset
            .get("size")
            .and_then(Value::as_u64)
            .filter(|size| *size > 0 && *size <= MAX_AGENT_BYTES)
            .ok_or_else(|| format!("GitHub returned an invalid size for {asset_name}."))?;
        let download_url = asset
            .get("browser_download_url")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("GitHub did not provide a download URL for {asset_name}."))?;
        let parsed_url = reqwest::Url::parse(download_url)
            .map_err(|error| format!("GitHub returned an invalid download URL: {error}"))?;
        if parsed_url.scheme() != "https"
            || parsed_url.host_str() != Some("github.com")
            || !parsed_url
                .path()
                .starts_with(&format!("/{REPOSITORY}/releases/download/"))
        {
            return Err("The release asset URL is not from the Merka GitHub repository.".into());
        }

        let release_url = release
            .get("html_url")
            .and_then(Value::as_str)
            .filter(|url| url.starts_with(&format!("https://github.com/{REPOSITORY}/releases/")))
            .ok_or_else(|| format!("GitHub returned an invalid release page for {tag}."))?
            .to_owned();
        let channel = if release
            .get("prerelease")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            "prerelease"
        } else {
            "stable"
        };

        return Ok(ReleaseAsset {
            info: AgentCoreRelease {
                version,
                channel: channel.to_owned(),
                asset_name,
                release_url,
            },
            download_url: download_url.to_owned(),
            size,
            sha256: digest,
        });
    }

    if expected_version.is_some() {
        Err(
            "That Merka release is no longer available. Check the latest release and try again."
                .into(),
        )
    } else {
        Err("No published Merka release contains an agent-core build for this computer.".into())
    }
}

#[tauri::command]
pub async fn latest_agent_core_release() -> Result<AgentCoreRelease, String> {
    Ok(find_agent_core_release(None).await?.info)
}

fn emit_progress(
    app: &AppHandle,
    phase: &'static str,
    downloaded_bytes: u64,
    total_bytes: u64,
    progress: u8,
) -> Result<(), String> {
    app.emit(
        "agent-core-install-progress",
        InstallProgress {
            phase,
            downloaded_bytes,
            total_bytes,
            progress,
        },
    )
    .map_err(|error| format!("Could not update installation progress: {error}"))
}

fn ensure_install_directory(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                    .map_err(|error| format!("Could not secure {}: {error}", path.display()))?;
            }
            Ok(())
        }
        Ok(_) => Err(format!(
            "The required Merka install path is not a regular folder: {}",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(path)
                .map_err(|error| format!("Could not create {}: {error}", path.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                    .map_err(|error| format!("Could not secure {}: {error}", path.display()))?;
            }
            Ok(())
        }
        Err(error) => Err(format!("Could not inspect {}: {error}", path.display())),
    }
}

fn ensure_service_directories(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let home = home_dir(app)?;
    let merka_dir = home.join("merka");
    let services_dir = merka_dir.join("services");
    let binary_dir = services_dir.join("bin");
    ensure_install_directory(&merka_dir)?;
    ensure_install_directory(&services_dir)?;
    ensure_install_directory(&binary_dir)?;
    Ok((services_dir, binary_dir))
}

async fn install_release(app: &AppHandle, release: ReleaseAsset) -> Result<(), String> {
    let destination = agent_core_path(app)?;
    if agent_file_exists(&destination)? {
        return Err("Merka agent-core is already installed.".into());
    }

    let (services_dir, binary_dir) = ensure_service_directories(app)?;
    let file_name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Could not determine the agent-core executable name.".to_owned())?;
    let partial = binary_dir.join(format!("{file_name}.partial"));
    if let Ok(metadata) = fs::symlink_metadata(&partial) {
        if metadata.file_type().is_dir() {
            return Err("A directory is blocking the temporary agent download.".into());
        }
        fs::remove_file(&partial)
            .map_err(|error| format!("Could not clear the previous partial download: {error}"))?;
    }

    let client = client()?;
    let response = client
        .get(&release.download_url)
        .header(
            USER_AGENT,
            concat!("Merka-Desktop/", env!("CARGO_PKG_VERSION")),
        )
        .send()
        .await
        .map_err(|error| format!("Could not download agent-core: {error}"))?
        .error_for_status()
        .map_err(|error| format!("The agent-core download failed: {error}"))?;
    if response
        .content_length()
        .is_some_and(|length| length != release.size)
    {
        return Err("The release download size does not match GitHub's asset metadata.".into());
    }

    let mut output = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)
        .await
        .map_err(|error| format!("Could not create a temporary agent download: {error}"))?;
    let mut stream = response.bytes_stream();
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;
    let mut last_progress = 0;
    emit_progress(app, "downloading", 0, release.size, 0)?;

    while let Some(chunk) = stream.next().await {
        let chunk =
            chunk.map_err(|error| format!("The agent-core download was interrupted: {error}"))?;
        downloaded = downloaded
            .checked_add(chunk.len() as u64)
            .filter(|size| *size <= release.size && *size <= MAX_AGENT_BYTES)
            .ok_or_else(|| "The downloaded agent exceeded its published size.".to_owned())?;
        hasher.update(&chunk);
        tokio::io::AsyncWriteExt::write_all(&mut output, &chunk)
            .await
            .map_err(|error| format!("Could not save the agent-core download: {error}"))?;
        let progress = ((downloaded.saturating_mul(85) / release.size).min(85)) as u8;
        if progress != last_progress {
            emit_progress(app, "downloading", downloaded, release.size, progress)?;
            last_progress = progress;
        }
    }

    tokio::io::AsyncWriteExt::flush(&mut output)
        .await
        .map_err(|error| format!("Could not finish saving the agent-core download: {error}"))?;
    drop(output);

    if downloaded != release.size {
        let _ = fs::remove_file(&partial);
        return Err("The downloaded agent size does not match GitHub's asset metadata.".into());
    }

    emit_progress(app, "verifying", downloaded, release.size, 90)?;
    let actual_digest = format!("{:x}", hasher.finalize());
    if actual_digest != release.sha256 {
        let _ = fs::remove_file(&partial);
        return Err(
            "The agent-core SHA-256 digest does not match GitHub's release metadata.".into(),
        );
    }

    let installed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before the Unix epoch: {error}"))?
        .as_secs();
    let installed = serde_json::json!({
        "agentCore": {
            "version": release.info.version,
            "channel": release.info.channel,
            "assetName": release.info.asset_name,
            "sha256": release.sha256,
            "installedAt": installed_at
        }
    });
    let installed_path = services_dir.join("installed.json");
    let installed_temp = services_dir.join("installed.json.partial");
    match fs::symlink_metadata(&installed_path) {
        Ok(_) => {
            return Err(
                "The Merka installed-package record already exists; repair is required.".into(),
            )
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "Could not inspect the installed-package record: {error}"
            ))
        }
    }
    if let Ok(metadata) = fs::symlink_metadata(&installed_temp) {
        if metadata.file_type().is_dir() {
            return Err("A directory is blocking the installed agent record.".into());
        }
        fs::remove_file(&installed_temp)
            .map_err(|error| format!("Could not clear the previous agent record: {error}"))?;
    }
    let installed_bytes = serde_json::to_vec_pretty(&installed)
        .map_err(|error| format!("Could not record the installed agent version: {error}"))?;
    let mut installed_file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&installed_temp)
        .await
        .map_err(|error| format!("Could not save the installed agent version: {error}"))?;
    tokio::io::AsyncWriteExt::write_all(&mut installed_file, &installed_bytes)
        .await
        .map_err(|error| format!("Could not save the installed agent version: {error}"))?;
    tokio::io::AsyncWriteExt::flush(&mut installed_file)
        .await
        .map_err(|error| format!("Could not finish saving the installed agent version: {error}"))?;
    drop(installed_file);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(&partial, fs::Permissions::from_mode(0o700))
            .await
            .map_err(|error| format!("Could not set agent-core executable permissions: {error}"))?;
        tokio::fs::set_permissions(&installed_temp, fs::Permissions::from_mode(0o600))
            .await
            .map_err(|error| format!("Could not secure the installed agent record: {error}"))?;
    }

    emit_progress(app, "installing", downloaded, release.size, 95)?;
    fs::rename(&partial, &destination).map_err(|error| {
        let _ = fs::remove_file(&installed_temp);
        format!("Could not install agent-core in the Merka service folder: {error}")
    })?;
    if let Err(error) = fs::rename(&installed_temp, &installed_path) {
        let _ = fs::remove_file(&destination);
        let _ = fs::remove_file(&installed_temp);
        return Err(format!(
            "Could not finalize the installed agent record: {error}"
        ));
    }

    emit_progress(app, "complete", downloaded, release.size, 100)?;
    Ok(())
}

#[tauri::command]
pub async fn install_agent_core(
    app: AppHandle,
    state: State<'_, InstallState>,
    expected_version: String,
) -> Result<(), String> {
    if state
        .in_progress
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("An agent-core installation is already in progress.".into());
    }
    let _guard = InstallGuard(&state.in_progress);

    let release = find_agent_core_release(Some(&expected_version)).await?;
    install_release(&app, release).await
}

#[tauri::command]
pub fn exit_application(app: AppHandle) {
    app.exit(0);
}

#[cfg(all(
    test,
    any(
        target_os = "windows",
        all(target_os = "macos", target_arch = "aarch64")
    )
))]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn installed_agent_fixture(executable: bool) -> (TestDirectory, PathBuf, PathBuf) {
        let directory = TestDirectory(std::env::temp_dir().join(format!(
            "merka-agent-install-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        )));
        let binary_dir = directory.0.join("bin");
        fs::create_dir_all(&binary_dir).unwrap();
        let binary_path = binary_dir.join(if cfg!(target_os = "windows") {
            "agent-core.exe"
        } else {
            "agent-core"
        });
        let contents = b"trusted agent core fixture";
        fs::write(&binary_path, contents).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if executable { 0o700 } else { 0o600 };
            fs::set_permissions(&binary_path, fs::Permissions::from_mode(mode)).unwrap();
        }

        let record_path = directory.0.join("installed.json");
        let record = serde_json::json!({
            "agentCore": {
                "version": "1.2.3",
                "assetName": target_asset_name("1.2.3").unwrap(),
                "sha256": format!("{:x}", Sha256::digest(contents)),
                "installedAt": 1
            }
        });
        fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();

        (directory, binary_path, record_path)
    }

    #[test]
    fn installed_agent_requires_a_matching_recorded_digest() {
        let (_directory, binary_path, record_path) = installed_agent_fixture(true);
        assert!(is_agent_installed(&binary_path, &record_path).unwrap());

        fs::write(&binary_path, b"corrupt agent core fixture").unwrap();
        let error = is_agent_installed(&binary_path, &record_path).unwrap_err();
        assert!(error.contains("SHA-256"));
    }

    #[test]
    fn installed_agent_requires_the_expected_release_artifact() {
        let (_directory, binary_path, record_path) = installed_agent_fixture(true);
        let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
        record["agentCore"]["assetName"] = Value::String("unexpected-agent".into());
        fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();

        let error = is_agent_installed(&binary_path, &record_path).unwrap_err();
        assert!(error.contains("unexpected release artifact"));
    }

    #[cfg(unix)]
    #[test]
    fn installed_agent_requires_executable_permissions() {
        let (_directory, binary_path, record_path) = installed_agent_fixture(false);
        let error = is_agent_installed(&binary_path, &record_path).unwrap_err();
        assert!(error.contains("not executable"));
    }
}
