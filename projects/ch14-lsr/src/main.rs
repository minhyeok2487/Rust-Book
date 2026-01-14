use chrono::{DateTime, Local};
use clap::Parser;
use std::error::Error;
use std::fs::{self, Metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of ls")]
struct Args {
    /// Paths to list
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,

    /// Long listing format
    #[arg(short = 'l', long)]
    long: bool,

    /// Show hidden files
    #[arg(short = 'a', long)]
    all: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for path in &args.paths {
        if path.is_dir() {
            list_dir(path, &args)?;
        } else if path.exists() {
            list_entry(path, &args)?;
        } else {
            eprintln!("{}: No such file or directory", path.display());
        }
    }
    Ok(())
}

fn list_dir(path: &PathBuf, args: &Args) -> MyResult<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| args.all || !is_hidden(p))
        .collect();

    entries.sort();

    for entry in entries {
        list_entry(&entry, args)?;
    }
    Ok(())
}

fn list_entry(path: &PathBuf, args: &Args) -> MyResult<()> {
    let metadata = path.metadata()?;

    if args.long {
        let mode = format_mode(&metadata);
        let nlink = metadata.nlink();
        let size = metadata.len();
        let mtime: DateTime<Local> = metadata.modified()?.into();
        let name = path.file_name().unwrap_or_default().to_string_lossy();

        println!(
            "{} {:>3} {:>8} {} {}",
            mode,
            nlink,
            size,
            mtime.format("%b %d %H:%M"),
            name
        );
    } else {
        println!("{}", path.file_name().unwrap_or_default().to_string_lossy());
    }
    Ok(())
}

fn is_hidden(path: &PathBuf) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}

fn format_mode(metadata: &Metadata) -> String {
    let mode = metadata.permissions().mode();
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.is_symlink() {
        'l'
    } else {
        '-'
    };

    let user = triplet(mode, 6);
    let group = triplet(mode, 3);
    let other = triplet(mode, 0);

    format!("{}{}{}{}", file_type, user, group, other)
}

fn triplet(mode: u32, shift: u32) -> String {
    let mode = (mode >> shift) & 0o7;
    let r = if mode & 0o4 != 0 { 'r' } else { '-' };
    let w = if mode & 0o2 != 0 { 'w' } else { '-' };
    let x = if mode & 0o1 != 0 { 'x' } else { '-' };
    format!("{}{}{}", r, w, x)
}
