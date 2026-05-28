mod scan;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use scan::{scan_paths, ScanOptions};

const USAGE: &str = "inodescan - report files that share a hard-linked inode\n\nUsage:\n  inodescan [OPTIONS] <PATH>...\n\nOptions:\n  -m, --min-links <N>  Minimum paths sharing an inode (default: 2)\n  -d, --max-depth <N>  Limit recursion depth\n  -h, --help           Print this help\n";

#[derive(Debug)]
struct Cli {
    min_links: u64,
    max_depth: Option<usize>,
    roots: Vec<PathBuf>,
}

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run<I>(args: I) -> Result<ExitCode, String>
where
    I: IntoIterator<Item = String>,
{
    let cli = match parse_args(args)? {
        Some(cli) => cli,
        None => {
            print!("{USAGE}");
            return Ok(ExitCode::SUCCESS);
        }
    };

    let report = scan_paths(
        &cli.roots,
        &ScanOptions {
            min_links: cli.min_links,
            max_depth: cli.max_depth,
        },
    );

    for group in &report.groups {
        println!(
            "inode {} on device {} ({} links)",
            group.inode, group.device, group.nlink
        );
        for path in &group.paths {
            println!("  {}", path.display());
        }
        println!();
    }

    println!(
        "{} file(s) scanned, {} shared inode group(s), {} error(s)",
        report.files_seen,
        report.groups.len(),
        report.errors.len()
    );

    for error in &report.errors {
        eprintln!("warning: {}: {}", error.path.display(), error.message);
    }

    if report.errors.is_empty() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

fn parse_args<I>(args: I) -> Result<Option<Cli>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut min_links = 2_u64;
    let mut max_depth = None;
    let mut roots = Vec::new();
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "-m" | "--min-links" => {
                let value = args.next().ok_or("missing value for --min-links")?;
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| "min-links must be an integer")?;
                if parsed < 2 {
                    return Err("min-links must be at least 2".to_string());
                }
                min_links = parsed;
            }
            "-d" | "--max-depth" => {
                let value = args.next().ok_or("missing value for --max-depth")?;
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| "max-depth must be an integer")?;
                max_depth = Some(parsed);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => roots.push(PathBuf::from(value)),
        }
    }

    if roots.is_empty() {
        return Err("provide at least one path to scan".to_string());
    }

    Ok(Some(Cli {
        min_links,
        max_depth,
        roots,
    }))
}
