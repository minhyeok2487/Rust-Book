use clap::Parser;
use regex::Regex;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use walkdir::WalkDir;

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(author, version, about = "Rust version of grep")]
struct Args {
    /// Search pattern (regex)
    pattern: String,

    /// Input file(s)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Case insensitive
    #[arg(short = 'i', long)]
    insensitive: bool,

    /// Invert match
    #[arg(short = 'v', long)]
    invert_match: bool,

    /// Count matches
    #[arg(short = 'c', long)]
    count: bool,

    /// Recursive search
    #[arg(short = 'r', long)]
    recursive: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> MyResult<()> {
    let pattern = build_pattern(&args.pattern, args.insensitive)?;
    let files = find_files(&args.files, args.recursive);
    let show_filename = files.len() > 1;

    for filename in &files {
        match open(filename) {
            Err(e) => eprintln!("{}: {}", filename, e),
            Ok(reader) => {
                let results = search(reader, &pattern, args.invert_match);
                print_results(&results, filename, show_filename, args.count);
            }
        }
    }

    Ok(())
}

fn build_pattern(pattern: &str, insensitive: bool) -> MyResult<Regex> {
    let pattern = if insensitive {
        format!("(?i){}", pattern)
    } else {
        pattern.to_string()
    };
    Regex::new(&pattern).map_err(|e| e.into())
}

fn find_files(paths: &[String], recursive: bool) -> Vec<String> {
    let mut files = Vec::new();

    for path in paths {
        if path == "-" {
            files.push("-".to_string());
        } else if recursive {
            for entry in WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
            {
                files.push(entry.path().display().to_string());
            }
        } else {
            files.push(path.to_string());
        }
    }

    files
}

fn search(
    reader: impl BufRead,
    pattern: &Regex,
    invert: bool,
) -> Vec<String> {
    reader
        .lines()
        .filter_map(|line| {
            let line = line.ok()?;
            let matches = pattern.is_match(&line);
            let include = if invert { !matches } else { matches };
            if include {
                Some(line)
            } else {
                None
            }
        })
        .collect()
}

fn print_results(
    results: &[String],
    filename: &str,
    show_filename: bool,
    count_only: bool,
) {
    if count_only {
        if show_filename {
            println!("{}:{}", filename, results.len());
        } else {
            println!("{}", results.len());
        }
    } else {
        for line in results {
            if show_filename && filename != "-" {
                println!("{}:{}", filename, line);
            } else {
                println!("{}", line);
            }
        }
    }
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
