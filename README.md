# inodescan-cli

Small Rust utility for checking a directory tree for hard links. It walks the
paths you pass, groups regular files by device and inode, and prints groups that
meet your minimum shared-path count.

This started as a way to learn how inode numbers behave on Linux while auditing
environment folders for duplicate files.

## What it does

- Accepts one or more roots, so you can compare several directories in one run.
- Uses `symlink_metadata` while walking, so symbolic links are skipped instead of followed.
- Groups files by `(device, inode)` and reports each group with its link count.
- Applies `--min-links` after the walk, using the number of paths found in this scan.
- Supports `--max-depth` when you only want the top levels of a large tree.
- Keeps going after unreadable entries and prints warnings at the end.
- Exits with `1` when warnings were recorded, `2` for CLI mistakes, and `0` otherwise.

## Usage

```sh
cargo run -- /var --min-links 2
```

Limit the walk and compare two roots:

```sh
cargo run -- /etc /srv --min-links 3 --max-depth 2
```

Sample output shape:

```text
inode 123456 on device 2049 (2 links)
  /var/tmp/a.txt
  /var/tmp/b.txt

42 file(s) scanned, 1 shared inode group(s), 0 error(s)
```

## Caveats

- Unix-only: it uses `std::os::unix::fs::MetadataExt` for device and inode numbers.
- The threshold counts paths discovered inside the supplied roots, not the raw `nlink` value from the filesystem.
- Directory hard links are not traversed; only regular files are grouped.
- Permission errors are reported but do not stop the rest of the scan.

## Tests

```sh
cargo test
```

The tests create temporary directories, make hard links with `std::fs::hard_link`, and check grouping, depth limits, and missing paths.
