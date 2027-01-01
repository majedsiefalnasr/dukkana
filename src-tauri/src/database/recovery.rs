//! Resolve authenticated official age v1.4.0 PQ helpers from application resources.
use super::{Failure, Result};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{mpsc, OnceLock},
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

static RESOURCE_DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

pub fn set_resource_directory(directory: PathBuf) {
    let _ = RESOURCE_DIRECTORY.set(directory);
}

fn configured_age() -> Option<PathBuf> {
    #[cfg(any(test, feature = "desktop-e2e"))]
    if let Some(path) = std::env::var_os("DUKKANA_VERIFIED_AGE") {
        return Some(path.into());
    }
    let arch = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "darwin-arm64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "darwin-x64"
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        "win32-x64"
    } else {
        return None;
    };
    let tools = RESOURCE_DIRECTORY.get()?.join("age-tools");
    let architecture = tools.join(arch);
    for directory in [&tools, &architecture] {
        let metadata = fs::symlink_metadata(directory).ok()?;
        if !metadata.is_dir() || is_link(&metadata) {
            return None;
        }
    }
    Some(architecture.join(if cfg!(windows) { "age.exe" } else { "age" }))
}

pub const FORMAT: &str = "age-pq-v1";
const ALPHABET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

// Bech32 checksum as used by the native age identity and recipient encodings.
fn checksum(value: &[u8], hrp: &[u8]) -> bool {
    let mut state = 1u32;
    let mut update = |value| {
        let top = state >> 25;
        state = ((state & 0x1ffffff) << 5) ^ value;
        for (i, generator) in [0x3b6a57b2, 0x26508e6d, 0x1ea119fa, 0x3d4233dd, 0x2a1462b3]
            .into_iter()
            .enumerate()
        {
            if (top >> i) & 1 != 0 {
                state ^= generator;
            }
        }
    };
    for &byte in hrp {
        update(u32::from(byte >> 5));
    }
    update(0);
    for &byte in hrp {
        update(u32::from(byte & 31));
    }
    for &byte in value {
        let Some(index) = ALPHABET
            .iter()
            .position(|&digit| digit == byte.to_ascii_lowercase())
        else {
            return false;
        };
        update(index as u32);
    }
    state == 1
}

pub fn identity_valid(identity: &[u8]) -> bool {
    identity.len() == 77
        && identity.starts_with(b"AGE-SECRET-KEY-PQ-1")
        && !identity.iter().any(u8::is_ascii_lowercase)
        && checksum(&identity[19..], b"age-secret-key-pq-")
}

pub fn recipient_valid(recipient: &str) -> bool {
    recipient.len() == 1959
        && recipient.starts_with("age1pq1")
        && !recipient.bytes().any(|byte| byte.is_ascii_uppercase())
        && checksum(&recipient.as_bytes()[7..], b"age1pq")
}

fn pinned_hashes() -> Option<(&'static str, &'static str)> {
    // Match scripts/provision-age.mjs, authenticated official release assets.
    if cfg!(all(windows, target_arch = "x86_64")) {
        Some((
            "9524968f96e3295ff5366c722aa60270e6833f3e4f6886660558fba34fc377a7",
            "79a2c0a7be8146525a883ce1e2614289f158bc33607e4d5d7f9b4cad6056ef43",
        ))
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some((
            "07af3c9eb6db71ff3a59ab89a08fa7af08bd80bbf4d8295b1c5fe0a61de2dc81",
            "950cb06b5860ead929d6723d71e9aa126ff6a70f49ed3c7084a1e416dd78f152",
        ))
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some((
            "25b244c6fca260dd487b6374b735cee50846462a2c8a9c15c476decd275bfca4",
            "04e7d38c1e22b31e8fb869c24e459bf2b73df09f4922cd7f6bb9a182be73113b",
        ))
    } else {
        None
    }
}

fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}

fn verify(path: &Path, expected: &str) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|_| Failure::RecoveryHelperUnavailable)?;
    if !metadata.is_file() || is_link(&metadata) {
        return Err(Failure::RecoveryHelperUnavailable);
    }
    let file = fs::File::open(path).map_err(|_| Failure::RecoveryHelperUnavailable)?;
    if !file
        .metadata()
        .map_err(|_| Failure::RecoveryHelperUnavailable)?
        .is_file()
    {
        return Err(Failure::RecoveryHelperUnavailable);
    }
    let mut digest = Sha256::new();
    let size = std::io::copy(&mut file.take(32 * 1024 * 1024 + 1), &mut digest)
        .map_err(|_| Failure::RecoveryHelperUnavailable)?;
    if size > 32 * 1024 * 1024 || format!("{:x}", digest.finalize()) != expected {
        return Err(Failure::RecoveryHelperUnavailable);
    }
    Ok(())
}

fn verified_tools(age: Option<PathBuf>) -> Result<(PathBuf, PathBuf, &'static str, &'static str)> {
    let age = age
        .filter(|path| path.is_absolute())
        .ok_or(Failure::RecoveryHelperUnavailable)?;
    let (age_hash, keygen_hash) = pinned_hashes().ok_or(Failure::RecoveryHelperUnavailable)?;
    let keygen = age.with_file_name(if cfg!(windows) {
        "age-keygen.exe"
    } else {
        "age-keygen"
    });
    verify(&age, age_hash)?;
    verify(&keygen, keygen_hash)?;
    Ok((age, keygen, age_hash, keygen_hash))
}

#[cfg(test)]
fn keygen_path(age: Option<PathBuf>) -> Result<PathBuf> {
    let (_, keygen, _, _) = verified_tools(age)?;
    Ok(keygen)
}

enum RunError {
    HelperUnavailable,
    NonZeroExit,
}

fn run_inner(
    binary: &Path,
    expected_hash: &str,
    args: &[&OsStr],
    input: &[u8],
    max_output: u64,
    timeout: Duration,
) -> std::result::Result<Zeroizing<Vec<u8>>, RunError> {
    verify(binary, expected_hash).map_err(|_| RunError::HelperUnavailable)?;
    let mut child = Command::new(binary)
        .args(args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| RunError::HelperUnavailable)?;
    let mut stdin = child.stdin.take().ok_or(RunError::HelperUnavailable)?;
    let stdout = child.stdout.take().ok_or(RunError::HelperUnavailable)?;
    let input = Zeroizing::new(input.to_vec());
    let (written_tx, written_rx) = mpsc::channel();
    let (output_tx, output_rx) = mpsc::channel();
    thread::spawn(move || {
        let result = stdin.write_all(&input);
        drop(stdin);
        let _ = written_tx.send(result);
    });
    thread::spawn(move || {
        let mut output = Zeroizing::new(Vec::new());
        let limit = max_output.saturating_add(1);
        let result = stdout.take(limit).read_to_end(&mut output).map(|_| output);
        let _ = output_tx.send(result);
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RunError::HelperUnavailable);
            }
        }
    };
    let written = written_rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| RunError::HelperUnavailable)?;
    let output = output_rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| RunError::HelperUnavailable)?
        .map_err(|_| RunError::HelperUnavailable)?;
    if !status.success() {
        return Err(RunError::NonZeroExit);
    }
    if written.is_err() || output.len() as u64 > max_output {
        return Err(RunError::HelperUnavailable);
    }
    Ok(output)
}

fn run(
    binary: &Path,
    expected_hash: &str,
    args: &[&OsStr],
    input: &[u8],
    max_output: u64,
    timeout: Duration,
) -> Result<Zeroizing<Vec<u8>>> {
    run_inner(binary, expected_hash, args, input, max_output, timeout)
        .map_err(|_| Failure::RecoveryHelperUnavailable)
}

pub fn generate() -> Result<(Zeroizing<Vec<u8>>, String)> {
    let (_, binary, _, keygen_hash) = verified_tools(configured_age())?;
    let output = run(
        &binary,
        keygen_hash,
        &[],
        &[],
        4096,
        Duration::from_secs(30),
    )?;
    let mut identities = output
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty() && !line.starts_with(b"#"));
    let identity = identities
        .next()
        .filter(|line| identity_valid(line))
        .ok_or(Failure::RecoveryHelperUnavailable)?;
    if identities.next().is_some() {
        return Err(Failure::RecoveryHelperUnavailable);
    }
    let identity = Zeroizing::new(identity.to_vec());
    let recipient = derive_recipient(&binary, keygen_hash, &identity)?;
    Ok((identity, recipient))
}

fn derive_recipient(binary: &Path, keygen_hash: &str, identity: &[u8]) -> Result<String> {
    if !identity_valid(identity) {
        return Err(Failure::DatabaseInvalid);
    }
    let recipient = run(
        binary,
        keygen_hash,
        &[OsStr::new("-y")],
        identity,
        4096,
        Duration::from_secs(30),
    )?;
    let recipient = std::str::from_utf8(&recipient)
        .map_err(|_| Failure::RecoveryHelperUnavailable)?
        .trim_end();
    if !recipient_valid(recipient) {
        return Err(Failure::RecoveryHelperUnavailable);
    }
    Ok(recipient.to_owned())
}

pub fn verify_binding(identity: &[u8], expected: &str) -> Result<()> {
    let (_, binary, _, keygen_hash) = verified_tools(configured_age())?;
    if derive_recipient(&binary, keygen_hash, identity)? != expected {
        return Err(Failure::DatabaseInvalid);
    }
    Ok(())
}

/// Encrypt a bounded payload using the verified bundled official Go `age` binary
/// and a native post-quantum recipient (`age1pq1...`).
pub fn encrypt(recipient: &str, payload: &[u8], max_archive: u64) -> Result<Zeroizing<Vec<u8>>> {
    if !recipient_valid(recipient) {
        return Err(Failure::DatabaseInvalid);
    }
    if payload.len() as u64 > max_archive {
        return Err(Failure::BackupTooLarge);
    }
    let (age, _, age_hash, _) = verified_tools(configured_age())?;
    run(
        &age,
        age_hash,
        &[OsStr::new("-e"), OsStr::new("-r"), OsStr::new(recipient)],
        payload,
        max_archive,
        Duration::from_secs(60),
    )
}

struct TempCiphertext(PathBuf);

impl Drop for TempCiphertext {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Decrypt a bounded archive using the verified bundled official Go `age` binary
/// and a native post-quantum identity (`AGE-SECRET-KEY-PQ-1...`).
/// Only ciphertext touches the staging directory; identity is sent over stdin.
pub fn decrypt(
    identity: &[u8],
    archive: &[u8],
    staging_dir: &Path,
    max_payload: u64,
    max_archive: u64,
) -> Result<Zeroizing<Vec<u8>>> {
    if !identity_valid(identity) {
        return Err(Failure::BackupVerificationFailed);
    }
    if archive.len() as u64 > max_archive {
        return Err(Failure::BackupTooLarge);
    }
    let (age, _, age_hash, _) = verified_tools(configured_age())?;
    let mut name_bytes = [0u8; 8];
    getrandom::fill(&mut name_bytes).map_err(|_| Failure::OperationFailed)?;
    let temp_path = staging_dir.join(format!("verify-in-{}.age", super::hex(&name_bytes)));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temp_path)
        .map_err(|_| Failure::StorageUnavailable)?;
    let guard = TempCiphertext(temp_path);
    file.write_all(archive)
        .and_then(|_| file.sync_all())
        .map_err(|_| Failure::StorageUnavailable)?;
    drop(file);
    let output = run_inner(
        &age,
        age_hash,
        &[
            OsStr::new("-d"),
            OsStr::new("-i"),
            OsStr::new("-"),
            guard.0.as_os_str(),
        ],
        identity,
        max_payload,
        Duration::from_secs(60),
    )
    .map_err(|error| match error {
        RunError::NonZeroExit => Failure::BackupVerificationFailed,
        RunError::HelperUnavailable => Failure::RecoveryHelperUnavailable,
    })?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_or_unverified_helper_fails_closed() {
        assert!(keygen_path(None).is_err());
        assert!(keygen_path(Some(PathBuf::from("age"))).is_err());
        let directory = tempfile::tempdir().unwrap();
        let fake = directory.path().join("age");
        fs::write(&fake, b"not an authenticated binary").unwrap();
        assert!(keygen_path(Some(fake)).is_err());
    }
    #[test]
    fn rejects_nonregular_and_changed_helper_even_with_expected_digest() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("synthetic-helper");
        fs::write(&file, b"synthetic bytes").unwrap();
        let expected = format!("{:x}", Sha256::digest(b"synthetic bytes"));
        assert!(verify(&file, &expected).is_ok());
        assert!(verify(directory.path(), &expected).is_err());
        #[cfg(unix)]
        {
            let link = directory.path().join("symlink");
            std::os::unix::fs::symlink(&file, &link).unwrap();
            assert!(verify(&link, &expected).is_err());
        }
        fs::write(&file, b"changed bytes").unwrap();
        assert!(verify(&file, &expected).is_err());
    }

    #[test]
    fn pq_generation_checks_checksum_and_rejects_classic() {
        let (identity, recipient) = generate().unwrap();
        assert!(identity_valid(&identity));
        assert!(recipient_valid(&recipient));
        assert!(!identity_valid(b"AGE-SECRET-KEY-1INVALID"));
        assert!(!recipient_valid("age1invalid"));
        let mut damaged = Zeroizing::new(identity.to_vec());
        damaged[30] = if damaged[30] == b'Q' { b'P' } else { b'Q' };
        assert!(!identity_valid(&damaged));
    }
}
