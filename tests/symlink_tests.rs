#[path = "../src/scan.rs"]
mod scan;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use scan::{scan_paths, ScanOptions};

fn temp_root(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "inodescan-{label}-{}-{nanos}",
        process::id()
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn cleanup(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

#[test]
fn skips_symbolic_links() {
    let root = temp_root("symlink");
    let target = root.join("target.txt");
    let link = root.join("alias.txt");
    fs::write(&target, b"content").unwrap();
    symlink(&target, &link).unwrap();

    let report = scan_paths(&[root.clone()], &ScanOptions::default());

    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.files_seen, 1);
    assert!(report.groups.is_empty());
    cleanup(&root);
}
