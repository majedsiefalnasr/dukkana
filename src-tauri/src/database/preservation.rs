//! Raw preservation of unreadable data before an exceptional Restore.
//!
//! The copy is byte-for-byte and deliberately unverified: it is NOT a Safety Backup and may be
//! unrecoverable. Originals are only read here. Nothing in this module prunes the copies.

use super::{
    backup, exists, keys, sync_directory, Failure, Result, DATABASE, STALE_FILES, WINDOWS_KEY_FILES,
};
use std::{
    fs::{self, OpenOptions},
    io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const LEFTOVER_DIRECTORIES: [&str; 2] = ["restore.pending", "restore.retired"];

fn target_failure(reason: Failure) -> Failure {
    match reason {
        Failure::BackupTargetFull => Failure::RestorePreservationFull,
        _ => Failure::RestorePreservationUnavailable,
    }
}

fn copy_failure(reason: Failure) -> Failure {
    match reason {
        Failure::BackupTargetFull => Failure::RestorePreservationFull,
        _ => Failure::RestorePreservationFailed,
    }
}

fn io_failure(error: &io::Error) -> Failure {
    copy_failure(backup::map_io_error(error))
}

fn create_private_directory(path: &Path) -> Result<()> {
    #[cfg(unix)]
    let result = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(path)
    };
    #[cfg(not(unix))]
    let result = fs::DirBuilder::new().create(path);
    result.map_err(|error| target_failure(backup::map_io_error(&error)))
}

/// Copies one regular file if present. Links and special files are refused, never followed.
fn copy_file(from: &Path, to: &Path) -> Result<()> {
    let metadata = match fs::symlink_metadata(from) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_failure(&error)),
    };
    if !metadata.is_file() || backup::is_link(&metadata) {
        return Err(Failure::RestorePreservationFailed);
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0x100); // O_NOFOLLOW
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let mut source = options.open(from).map_err(|error| io_failure(&error))?;
    let handle_meta = source.metadata().map_err(|error| io_failure(&error))?;
    if !handle_meta.is_file() || backup::is_link(&handle_meta) {
        return Err(Failure::RestorePreservationFailed);
    }
    let mut copy = backup::open_private_new(to).map_err(copy_failure)?;
    let written = io::copy(&mut source, &mut copy).map_err(|error| io_failure(&error))?;
    copy.sync_all().map_err(|error| io_failure(&error))?;
    let copied = copy.metadata().map_err(|error| io_failure(&error))?.len();
    if written != handle_meta.len() || copied != handle_meta.len() {
        return Err(Failure::RestorePreservationFailed);
    }
    Ok(())
}

fn copy_all(db_directory: &Path, destination: &Path) -> Result<()> {
    for name in [DATABASE]
        .into_iter()
        .chain(STALE_FILES)
        .chain(WINDOWS_KEY_FILES)
    {
        copy_file(&db_directory.join(name), &destination.join(name))?;
    }
    for directory in LEFTOVER_DIRECTORIES {
        let from = db_directory.join(directory);
        if !exists(&from)? {
            continue;
        }
        let metadata = fs::symlink_metadata(&from).map_err(|error| io_failure(&error))?;
        if !metadata.is_dir() || backup::is_link(&metadata) {
            return Err(Failure::RestorePreservationFailed);
        }
        let to = destination.join(directory);
        create_private_directory(&to)?;
        for entry in fs::read_dir(&from).map_err(|error| io_failure(&error))? {
            let name = entry.map_err(|error| io_failure(&error))?.file_name();
            copy_file(&from.join(&name), &to.join(&name))?;
        }
        sync_directory(&to).map_err(|_| Failure::RestorePreservationFailed)?;
    }
    // Keep the key association: activation overwrites the canonical operating key.
    keys::copy(db_directory, destination)?;
    keys::copy(
        &db_directory.join("restore.pending"),
        &destination.join("restore.pending"),
    )
}

/// Creates a new uniquely named preservation directory holding every present data file and the
/// key association. On any failure only that partial directory is removed.
pub(super) fn preserve(
    db_directory: &Path,
    default_target: &Path,
    override_target: Option<&Path>,
) -> Result<PathBuf> {
    let target = backup::resolve_target(db_directory, default_target, override_target)
        .map_err(target_failure)?;
    if target.starts_with(db_directory) {
        return Err(Failure::RestorePreservationUnavailable);
    }
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Failure::RestorePreservationFailed)?
        .as_secs();
    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|_| Failure::RestorePreservationFailed)?;
    let destination = target.join(format!(
        "preserved-unreadable-{seconds}-{}",
        super::hex(&suffix)
    ));
    create_private_directory(&destination)?;
    let result = copy_all(db_directory, &destination).and_then(|()| {
        sync_directory(&destination)
            .and_then(|()| sync_directory(&target))
            .and_then(|()| match (override_target, target.parent()) {
                // The default directory may have just been created.
                (None, Some(parent)) => sync_directory(parent),
                _ => Ok(()),
            })
            .map_err(|_| Failure::RestorePreservationFailed)
    });
    if let Err(reason) = result {
        let _ = keys::delete(&destination.join("restore.pending"));
        let _ = keys::delete(&destination);
        let _ = fs::remove_dir_all(&destination);
        return Err(reason);
    }
    fault_point!("preservation_after_copy");
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_full_is_distinguished_from_other_preservation_errors() {
        #[cfg(unix)]
        let full = io::Error::from_raw_os_error(28);
        #[cfg(windows)]
        let full = io::Error::from_raw_os_error(112);
        assert_eq!(io_failure(&full), Failure::RestorePreservationFull);
        assert_eq!(
            target_failure(backup::map_io_error(&full)),
            Failure::RestorePreservationFull
        );
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert_eq!(io_failure(&denied), Failure::RestorePreservationFailed);
        assert_eq!(
            target_failure(backup::map_io_error(&denied)),
            Failure::RestorePreservationUnavailable
        );
    }
}
