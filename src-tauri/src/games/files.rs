use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".nvctl-bak");
    name.into()
}

pub(super) fn staged_file(path: &Path) -> io::Result<tempfile::NamedTempFile> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("File has no parent directory"))?;
    fs::create_dir_all(parent)?;
    tempfile::NamedTempFile::new_in(parent)
}

pub(super) fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use io::Write;
    let mut temp = staged_file(path)?;
    if let Ok(metadata) = fs::metadata(path) {
        temp.as_file().set_permissions(metadata.permissions())?;
    }
    temp.write_all(bytes)?;
    temp.persist(path)?;
    Ok(())
}

pub(super) fn staged_copy(
    source: &Path,
    destination: &Path,
) -> io::Result<tempfile::NamedTempFile> {
    let mut temp = staged_file(destination)?;
    let mut source = fs::File::open(source)?;
    io::copy(&mut source, &mut temp)?;
    temp.as_file()
        .set_permissions(source.metadata()?.permissions())?;
    Ok(temp)
}

pub(super) fn backup_once(path: &Path) -> io::Result<()> {
    let backup = backup_path(path);
    match fs::symlink_metadata(&backup) {
        Ok(meta) => return require_regular_backup(&backup, meta),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    match staged_copy(path, &backup)?.persist_noclobber(&backup) {
        Ok(_) => Ok(()),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {
            require_regular_backup(&backup, fs::symlink_metadata(&backup)?)
        }
        Err(error) => Err(error.error),
    }
}

fn require_regular_backup(path: &Path, metadata: fs::Metadata) -> io::Result<()> {
    if metadata.is_file() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Backup must be a regular file: {}", path.display()),
        ))
    }
}
