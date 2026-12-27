use snipcensor_platform::folder::{FolderWatch, OwnFiles, WatchError, QUEUE_LIMIT};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(6);
const QUIET: Duration = Duration::from_millis(900);

fn start(dir: &Path, own: OwnFiles) -> (FolderWatch, Receiver<PathBuf>) {
    let w = FolderWatch::start(&[dir.to_path_buf()], own).unwrap();
    std::thread::sleep(Duration::from_millis(300)); // let the OS backend arm
    w
}

fn name(p: PathBuf) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn reports_new_images_once_and_ignores_everything_else() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("old.png"), b"old").unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    let own = OwnFiles::default();
    let (_w, rx) = start(dir.path(), own.clone());

    std::fs::write(dir.path().join("notes.txt"), b"x").unwrap();
    std::fs::write(dir.path().join(".hidden.png"), b"x").unwrap();
    std::fs::write(dir.path().join("sub/deep.png"), b"x").unwrap();
    std::fs::write(dir.path().join("old.png"), b"changed").unwrap();
    let mine = dir.path().join("mine.png");
    own.add(&mine);
    std::fs::write(&mine, b"x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/hosts", dir.path().join("link.png")).unwrap();
    std::fs::write(dir.path().join("new.png"), b"x").unwrap();

    assert_eq!(name(rx.recv_timeout(WAIT).unwrap()), "new.png");
    assert!(
        rx.recv_timeout(QUIET).is_err(),
        "nothing else, and no repeat"
    );
}

#[test]
fn waits_for_slow_writes_and_renames() {
    let dir = tempfile::tempdir().unwrap();
    let (_w, rx) = start(dir.path(), OwnFiles::default());
    let tmp = dir.path().join(".Screenshot.png");
    let mut f = std::fs::File::create(&tmp).unwrap();
    for _ in 0..4 {
        f.write_all(&[1; 1000]).unwrap();
        std::thread::sleep(Duration::from_millis(60));
    }
    std::fs::rename(&tmp, dir.path().join("Screenshot.png")).unwrap();
    let p = rx.recv_timeout(WAIT).unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().len(), 4000);
}

#[test]
fn dropping_the_watch_stops_it() {
    let dir = tempfile::tempdir().unwrap();
    let (w, rx) = start(dir.path(), OwnFiles::default());
    drop(w);
    std::fs::write(dir.path().join("late.png"), b"x").unwrap();
    assert!(rx.recv_timeout(QUIET).is_err());
}

#[test]
fn a_burst_cannot_grow_the_queue_without_bound() {
    let dir = tempfile::tempdir().unwrap();
    let (w, rx) = start(dir.path(), OwnFiles::default());
    for i in 0..QUEUE_LIMIT * 3 {
        std::fs::write(dir.path().join(format!("{i}.png")), b"x").unwrap();
    }
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(rx.try_iter().count(), QUEUE_LIMIT);
    assert!(w.skipped() > 0);
}

#[test]
fn a_missing_folder_is_an_error() {
    let gone = std::env::temp_dir().join("snipcensor-does-not-exist");
    assert!(matches!(
        FolderWatch::start(&[gone], OwnFiles::default()),
        Err(WatchError::Unreadable)
    ));
}
