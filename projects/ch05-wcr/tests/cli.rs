use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch05-wcr";
const FOX: &str = "tests/inputs/fox.txt";
const ATLAMAL: &str = "tests/inputs/atlamal.txt";
const EMPTY: &str = "tests/inputs/empty.txt";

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
fn fox_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/fox.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(FOX)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn atlamal_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/atlamal.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(ATLAMAL)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn empty_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/empty.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(EMPTY)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn fox_lines() -> TestResult {
    let expected = fs::read_to_string("tests/expected/fox.txt.l.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-l", FOX])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn fox_words() -> TestResult {
    let expected = fs::read_to_string("tests/expected/fox.txt.w.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-w", FOX])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn fox_bytes() -> TestResult {
    let expected = fs::read_to_string("tests/expected/fox.txt.c.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-c", FOX])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn atlamal_chars() -> TestResult {
    let expected = fs::read_to_string("tests/expected/atlamal.txt.m.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-m", ATLAMAL])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn multiple_files() -> TestResult {
    let expected = fs::read_to_string("tests/expected/all.out")?;
    Command::cargo_bin(PRG)?
        .args(&[FOX, ATLAMAL])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn bytes_chars_conflict() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-c", "-m", FOX])
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be used with"));
    Ok(())
}
