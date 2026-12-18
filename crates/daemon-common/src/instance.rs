//! Unix daemonlar uchun yakka nusxa (`flock`) qulfi.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;

/// Fayl deskriptorini butun event loop davomida ochiq saqlang. Chiqishda
/// qulf faylini o'chirmang — aks holda boshqa jarayon uning inode'ini ushlab qolishi mumkin.
#[cfg(unix)]
pub fn start() -> Option<File> {
    let path = crate::settings::settings_path().with_file_name("daemon.lock");
    match acquire(&path) {
        Ok(guard) => guard,
        Err(err) => {
            eprintln!("{}: {err}", path.display());
            std::process::exit(1);
        }
    }
}

fn acquire(path: &Path) -> io::Result<Option<File>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    // File::try_lock uses nonblocking exclusive flock on macOS and Linux.
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(err)) => Err(err),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn duplicate_exits_and_restart_can_reuse_lock_file() {
        let path = std::env::temp_dir().join(format!("yangi-{}.lock", std::process::id()));
        let first = super::acquire(&path).unwrap().unwrap();
        assert!(super::acquire(&path).unwrap().is_none());
        drop(first);
        assert!(super::acquire(&path).unwrap().is_some());
        std::fs::remove_file(path).unwrap();
    }
}
