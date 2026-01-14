use clap::{Parser, ValueEnum};
use regex::Regex;
use std::error::Error;
use walkdir::{DirEntry, WalkDir};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum EntryType {
    #[value(name = "f")]
    File,
    #[value(name = "d")]
    Dir,
    #[value(name = "l")]
    Link,
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of find")]
struct Args {
    /// Search paths
    #[arg(default_value = ".")]
    paths: Vec<String>,

    /// Name pattern (regex)
    #[arg(short = 'n', long = "name", value_name = "NAME", num_args = 0..)]
    names: Vec<Regex>,

    /// Entry type
    #[arg(short = 't', long = "type", value_name = "TYPE", num_args = 0..)]
    entry_types: Vec<EntryType>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    for path in &args.paths {
        for entry in WalkDir::new(path) {
            match entry {
                Err(e) => eprintln!("{}", e),
                Ok(entry) => {
                    if matches_filters(&entry, &args) {
                        println!("{}", entry.path().display());
                    }
                }
            }
        }
    }
    Ok(())
}

fn matches_filters(entry: &DirEntry, args: &Args) -> bool {
    type_matches(entry, &args.entry_types) && name_matches(entry, &args.names)
}

fn type_matches(entry: &DirEntry, entry_types: &[EntryType]) -> bool {
    if entry_types.is_empty() {
        return true;
    }

    let file_type = entry.file_type();
    entry_types.iter().any(|t| match t {
        EntryType::File => file_type.is_file(),
        EntryType::Dir => file_type.is_dir(),
        EntryType::Link => file_type.is_symlink(),
    })
}

fn name_matches(entry: &DirEntry, names: &[Regex]) -> bool {
    if names.is_empty() {
        return true;
    }

    let file_name = entry.file_name().to_string_lossy();
    names.iter().any(|re| re.is_match(&file_name))
}
