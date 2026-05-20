//! Recursive hard-link discovery for local filesystems.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use std::os::unix::fs::MetadataExt;

/// Options controlling a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    /// Minimum number of discovered paths that must share an inode.
    pub min_links: u64,
    /// Optional recursion limit. A root itself is depth 0.
    pub max_depth: Option<usize>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self { min_links: 2, max_depth: None }
    }
}

/// A path that could not be inspected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub message: String,
}

/// Files sharing one device and inode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkGroup {
    pub device: u64,
    pub inode: u64,
    pub nlink: u64,
    pub paths: Vec<PathBuf>,
}

/// Result of scanning one or more roots.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ScanReport {
    pub groups: Vec<LinkGroup>,
    pub errors: Vec<ScanError>,
    pub files_seen: usize,
}

/// Walk the supplied roots and group regular files by `(device, inode)`.
pub fn scan_paths(roots: &[PathBuf], options: &ScanOptions) -> ScanReport {
    let mut report = ScanReport::default();
    let mut groups: BTreeMap<(u64, u64), LinkGroup> = BTreeMap::new();

    for root in roots {
        walk(root, 0, options, &mut groups, &mut report);
    }

    report.groups = groups
        .into_values()
        .filter(|group| group.paths.len() as u64 >= options.min_links)
        .collect();
    report
}

fn walk(
    path: &Path,
    depth: usize,
    options: &ScanOptions,
    groups: &mut BTreeMap<(u64, u64), LinkGroup>,
    report: &mut ScanReport,
) {
    if let Some(limit) = options.max_depth {
        if depth > limit {
            return;
        }
    }

    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            report.errors.push(ScanError {
                path: path.to_path_buf(),
                message: error.to_string(),
            });
            return;
        }
    };

    if metadata.file_type().is_symlink() {
        return;
    }

    if metadata.is_file() {
        record_file(path, &metadata, groups, report);
        return;
    }

    if !metadata.is_dir() {
        return;
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            report.errors.push(ScanError {
                path: path.to_path_buf(),
                message: error.to_string(),
            });
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                report.errors.push(ScanError {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                });
                continue;
            }
        };

        let entry_path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                report.errors.push(ScanError {
                    path: entry_path,
                    message: error.to_string(),
                });
                continue;
            }
        };

        if file_type.is_dir() {
            walk(&entry_path, depth + 1, options, groups, report);
        } else if file_type.is_file() {
            match entry.metadata() {
                Ok(metadata) => record_file(&entry_path, &metadata, groups, report),
                Err(error) => report.errors.push(ScanError {
                    path: entry_path,
                    message: error.to_string(),
                }),
            }
        }
    }
}

fn record_file(
    path: &Path,
    metadata: &fs::Metadata,
    groups: &mut BTreeMap<(u64, u64), LinkGroup>,
    report: &mut ScanReport,
) {
    report.files_seen += 1;
    let key = (metadata.dev(), metadata.ino());
    let group = groups.entry(key).or_insert_with(|| LinkGroup {
        device: key.0,
        inode: key.1,
        nlink: metadata.nlink(),
        paths: Vec::new(),
    });
    group.paths.push(path.to_path_buf());
}
