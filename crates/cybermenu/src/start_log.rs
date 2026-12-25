use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, ErrorKind};
use std::path::Path;

const LOG: &str = "mandymenu.log";
const POLICE_RECORD: &[u8] = b"mandymenu: police ";
const ARCHIVES: [&str; 3] = [
    "mandymenu.log.police.1",
    "mandymenu.log.police.2",
    "mandymenu.log.police.3",
];

pub(crate) fn open(folder: &Path) -> io::Result<File> {
    let current = folder.join(LOG);
    let Some(_) = regular_file(&current)? else {
        return OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(current);
    };
    match has_police_record(&current) {
        Ok(false) => File::create(current),
        Ok(true) if rotate(folder, &current).is_ok() => {
            OpenOptions::new().create(true).append(true).open(current)
        }
        // 读取或归档失败时，保留当前证据并追加本次记录。
        _ => OpenOptions::new().append(true).open(current),
    }
}

fn regular_file(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(Some(metadata)),
        Ok(_) => Err(io::Error::new(
            ErrorKind::InvalidData,
            "日志路径不是普通文件",
        )),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn has_police_record(path: &Path) -> io::Result<bool> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line)? != 0 {
        if line
            .windows(POLICE_RECORD.len())
            .any(|text| text == POLICE_RECORD)
        {
            return Ok(true);
        }
        line.clear();
    }
    Ok(false)
}

fn rotate(folder: &Path, current: &Path) -> io::Result<()> {
    let mut oldest = None;
    for name in ARCHIVES {
        let slot = folder.join(name);
        let Some(metadata) = regular_file(&slot)? else {
            return fs::rename(current, slot);
        };
        let modified = metadata.modified()?;
        if oldest.as_ref().is_none_or(|(time, _)| modified < *time) {
            oldest = Some((modified, slot));
        }
    }

    let (_, oldest) = oldest.expect("固定归档至少有一个位置");
    if !has_police_record(&oldest)? {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            "归档路径已被其他文件占用",
        ));
    }
    // 只移动当前日志。重命名失败时，现有归档和当前证据均保留。
    fs::rename(current, oldest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    const INCIDENT: &[u8] =
        b"INFO mandymenu::police_v24: mandymenu: police dispatch assigned=2\r\n";
    const STARTUP: &[u8] = b"INFO mandymenu::start: mandymenu: loaded\r\n";

    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "mandymenu-log-test-{}-{nonce}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            if let (Ok(folder), Ok(temp)) =
                (self.0.canonicalize(), std::env::temp_dir().canonicalize())
                && folder.parent() == Some(temp.as_path())
            {
                let _ = fs::remove_dir_all(folder);
            }
        }
    }

    #[test]
    fn incident_survives_restarts_without_police_activity() {
        let dir = TempFolder::new();
        open(&dir.0).unwrap().write_all(INCIDENT).unwrap();
        for _ in 0..6 {
            open(&dir.0).unwrap().write_all(STARTUP).unwrap();
        }
        assert_eq!(
            fs::read(dir.0.join("mandymenu.log.police.1")).unwrap(),
            INCIDENT
        );
        assert_eq!(fs::read(dir.0.join("mandymenu.log")).unwrap(), STARTUP);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }

    #[test]
    fn keeps_three_latest_incident_logs() {
        let dir = TempFolder::new();
        for round in 1..=5 {
            let mut log = open(&dir.0).unwrap();
            log.write_all(INCIDENT).unwrap();
            writeln!(log, "round {round}").unwrap();
            log.set_modified(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + round),
            )
            .unwrap();
        }
        drop(open(&dir.0).unwrap());
        let mut archived = ARCHIVES.map(|name| fs::read_to_string(dir.0.join(name)).unwrap());
        archived.sort();
        assert_eq!(
            archived,
            [3, 4, 5]
                .map(|round| format!("{}round {round}\n", std::str::from_utf8(INCIDENT).unwrap()))
        );
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 4);
    }

    #[test]
    fn blocked_rotation_appends_without_overwriting_other_files() {
        let dir = TempFolder::new();
        for name in ARCHIVES {
            fs::write(dir.0.join(name), b"other data").unwrap();
        }
        open(&dir.0).unwrap().write_all(INCIDENT).unwrap();
        open(&dir.0).unwrap().write_all(STARTUP).unwrap();
        assert_eq!(
            fs::read(dir.0.join("mandymenu.log")).unwrap(),
            [INCIDENT, STARTUP].concat()
        );
        for name in ARCHIVES {
            assert_eq!(fs::read(dir.0.join(name)).unwrap(), b"other data");
        }
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 4);
    }

    #[cfg(windows)]
    #[test]
    fn sharing_violation_preserves_current_and_previous_logs() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = TempFolder::new();
        for (index, name) in ARCHIVES.iter().enumerate() {
            let mut archive = File::create(dir.0.join(name)).unwrap();
            archive.write_all(INCIDENT).unwrap();
            archive
                .set_modified(
                    std::time::UNIX_EPOCH
                        + std::time::Duration::from_secs(1_700_000_000 + index as u64),
                )
                .unwrap();
        }
        // FILE_SHARE_READ：允许识别日志内容，阻止替换正在被读取的归档。
        let locked = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(dir.0.join(ARCHIVES[0]))
            .unwrap();
        open(&dir.0).unwrap().write_all(INCIDENT).unwrap();
        open(&dir.0).unwrap().write_all(STARTUP).unwrap();
        drop(locked);

        assert_eq!(
            fs::read(dir.0.join(LOG)).unwrap(),
            [INCIDENT, STARTUP].concat()
        );
        for name in ARCHIVES {
            assert_eq!(fs::read(dir.0.join(name)).unwrap(), INCIDENT);
        }
    }
}
