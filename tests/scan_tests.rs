#[path = "../src/scan.rs"]
mod scan;

use std::fs;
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
fn groups_files_by_inode() {
    let root = temp_root("group");
    let first = root.join("first.txt");
    let second = root.join("second.txt");
    let other = root.join("other.txt");
    fs::write(&first, b"same").unwrap();
    fs::hard_link(&first, &second).unwrap();
    fs::write(&other, b"different").unwrap();

    let report = scan_paths(&[root.clone()], &ScanOptions::default());

    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.files_seen, 3);
    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.groups[0].paths.len(), 2);
    assert!(report.groups[0].nlink >= 2);
    cleanup(&root);
}

#[test]
fn honors_min_links() {
    let root = temp_root("min-links");
    let first = root.join("a.bin");
    let second = root.join("b.bin");
    fs::write(&first, b"x").unwrap();
    fs::hard_link(&first, &second).unwrap();

    let report = scan_paths(
        &[root.clone()],
        &ScanOptions {
            min_links: 3,
            max_depth: None,
        },
    );

    assert_eq!(report.files_seen, 2);
    assert!(report.groups.is_empty());
    cleanup(&root);
}

#[test]
fn stops_at_max_depth() {
    let root = temp_root("depth");
    let nested = root.join("nested");
    fs::create_dir_all(&nested).unwrap();
    let top = root.join("top.txt");
    let deep = nested.join("deep.txt");
    fs::write(&top, b"depth").unwrap();
    fs::hard_link(&top, &deep).unwrap();

    let report = scan_paths(
        &[root.clone()],
        &ScanOptions {
            min_links: 2,
            max_depth: Some(0),
        },
    );

    assert_eq!(report.files_seen, 1);
    assert!(report.groups.is_empty());
    cleanup(&root);
}

#[test]
fn records_missing_root() {
    let root = temp_root("missing");
    let missing = root.join("does-not-exist");
    let report = scan_paths(
        &[missing],
        &ScanOptions {
            min_links: 2,
            max_depth: None,
        },
    );
    assert_eq!(report.files_seen, 0);
    assert_eq!(report.errors.len(), 1);
    cleanup(&root);
}
