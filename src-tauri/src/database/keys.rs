use super::{Failure, Key, Result};
use std::path::Path;
use zeroize::Zeroizing;

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use security_framework::passwords::{get_generic_password, set_generic_password};

    const SERVICE: &str = "Dukkana.ProtectedDatabase.v1";

    fn account(directory: &Path) -> Result<&str> {
        directory.to_str().ok_or(Failure::StorageUnavailable)
    }

    pub(super) fn load(directory: &Path) -> Result<Zeroizing<Key>> {
        let bytes = Zeroizing::new(get_generic_password(SERVICE, account(directory)?).map_err(
            |error| match error.code() {
                -25300 => Failure::KeyMissing,
                -25293 | -25308 | -128 => Failure::KeyDenied,
                _ => Failure::KeyUnavailable,
            },
        )?);
        Ok(Zeroizing::new(
            bytes
                .as_slice()
                .try_into()
                .map_err(|_| Failure::KeyInvalid)?,
        ))
    }

    pub(super) fn store(directory: &Path, key: &Key) -> Result<()> {
        set_generic_password(SERVICE, account(directory)?, key).map_err(|_| Failure::KeyUnavailable)
    }

    /// Duplicates the raw stored item, whatever its size, without interpreting it.
    pub(super) fn copy(from: &Path, to: &Path) -> Result<()> {
        match get_generic_password(SERVICE, account(from)?) {
            Ok(bytes) => {
                let bytes = Zeroizing::new(bytes);
                set_generic_password(SERVICE, account(to)?, &bytes)
                    .map_err(|_| Failure::KeyUnavailable)
            }
            Err(error) if error.code() == -25300 => Ok(()),
            Err(error) if matches!(error.code(), -25293 | -25308 | -128) => Err(Failure::KeyDenied),
            Err(_) => Err(Failure::KeyUnavailable),
        }
    }

    pub(super) fn delete(directory: &Path) -> Result<()> {
        match security_framework::passwords::delete_generic_password(SERVICE, account(directory)?) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == -25300 => Ok(()),
            Err(_) => Err(Failure::KeyUnavailable),
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{fs, io::Write};
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::{LocalFree, HLOCAL},
            Security::Cryptography::{
                CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
            },
        },
    };
    use zeroize::Zeroize;

    fn protect(data: &mut [u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len().try_into().map_err(|_| Failure::KeyInvalid)?,
            pbData: data.as_mut_ptr(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            if encrypt {
                CryptProtectData(
                    &input,
                    PCWSTR::null(),
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    None,
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                )
            }
            .map_err(|_| Failure::KeyDenied)?;
            let bytes = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
            let result = Zeroizing::new(bytes.to_vec());
            bytes.zeroize();
            let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
            Ok(result)
        }
    }

    pub(super) fn load(directory: &Path) -> Result<Zeroizing<Key>> {
        let mut blob =
            fs::read(directory.join("protected-key.blob")).map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound => Failure::KeyMissing,
                _ => Failure::KeyUnavailable,
            })?;
        let bytes = protect(&mut blob, false)?;
        Ok(Zeroizing::new(
            bytes
                .as_slice()
                .try_into()
                .map_err(|_| Failure::KeyInvalid)?,
        ))
    }

    pub(super) fn store(directory: &Path, key: &Key) -> Result<()> {
        let mut key = Zeroizing::new(*key);
        let protected = protect(key.as_mut(), true)?;
        // A partial pending blob is never loaded as an operating key.
        let pending = directory.join("protected-key.pending");
        let final_path = directory.join("protected-key.blob");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&pending)
            .map_err(|_| Failure::KeyUnavailable)?;
        file.write_all(&protected)
            .and_then(|_| file.sync_all())
            .map_err(|_| Failure::KeyUnavailable)?;
        drop(file);
        super::super::replace_file(&pending, &final_path).map_err(|_| Failure::KeyUnavailable)
    }

    /// The DPAPI blob is a file, preserved together with the other files.
    pub(super) fn copy(_: &Path, _: &Path) -> Result<()> {
        Ok(())
    }

    pub(super) fn delete(directory: &Path) -> Result<()> {
        match fs::remove_file(directory.join("protected-key.blob")) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(Failure::KeyUnavailable),
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod platform {
    use super::*;
    pub(super) fn load(_: &Path) -> Result<Zeroizing<Key>> {
        Err(Failure::KeyUnavailable)
    }
    pub(super) fn store(_: &Path, _: &Key) -> Result<()> {
        Err(Failure::KeyUnavailable)
    }
    pub(super) fn copy(_: &Path, _: &Path) -> Result<()> {
        Err(Failure::KeyUnavailable)
    }
    pub(super) fn delete(_: &Path) -> Result<()> {
        Err(Failure::KeyUnavailable)
    }
}

pub(super) fn load(directory: &Path) -> Result<Zeroizing<Key>> {
    platform::load(directory)
}
pub(super) fn store(directory: &Path, key: &Key) -> Result<()> {
    #[cfg(windows)]
    if directory
        .join("protected-key.blob")
        .try_exists()
        .map_err(|_| Failure::KeyUnavailable)?
    {
        return Err(Failure::KeyUnavailable);
    }
    platform::store(directory, key)
}

pub(super) fn replace(directory: &Path, key: &Key) -> Result<()> {
    platform::store(directory, key)
}
pub(super) fn copy(from: &Path, to: &Path) -> Result<()> {
    platform::copy(from, to)
}
pub(super) fn delete(directory: &Path) -> Result<()> {
    platform::delete(directory)
}
#[cfg(test)]
pub(super) fn remove(directory: &Path) {
    let _ = delete(directory);
}
