use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::NamedTempFile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch06-uniqr";
const CITIES: &str = "tests/inputs/cities.txt";
const SKIP: &str = "tests/inputs/skip.txt";

#[test]
fn usage() -> TestResult {
    for flag in &["-h", "--help"] {
        Command::cargo_bin(PRG)?
            .arg(flag)
            .assert()
            .stdout(predicate::str::contains("Usage"));
    }
    Ok(())
}

#[test]
fn cities_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(CITIES)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn cities_count() -> TestResult {
    let expected = fs::read_to_string("tests/expected/cities.txt.c.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-c", CITIES])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn skip_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/skip.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(SKIP)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn output_file() -> TestResult {
    let output = NamedTempFile::new()?;
    let output_path = output.path().to_str().unwrap();

    Command::cargo_bin(PRG)?
        .args(&[CITIES, output_path])
        .assert()
        .success()
        .stdout("");

    let actual = fs::read_to_string(output_path)?;
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;
    assert_eq!(actual, expected);

    Ok(())
}

#[test]
fn stdin_input() -> TestResult {
    let input = fs::read_to_string(CITIES)?;
    let expected = fs::read_to_string("tests/expected/cities.txt.out")?;

    Command::cargo_bin(PRG)?
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);

    Ok(())
}
