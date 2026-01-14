use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch04-headr";
const TEN: &str = "tests/inputs/ten.txt";
const ONE: &str = "tests/inputs/one.txt";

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
fn ten_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/ten.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(TEN)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn ten_n3() -> TestResult {
    let expected = fs::read_to_string("tests/expected/ten.txt.n3.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-n", "3", TEN])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn ten_c5() -> TestResult {
    let expected = fs::read_to_string("tests/expected/ten.txt.c5.out")?;
    Command::cargo_bin(PRG)?
        .args(&["-c", "5", TEN])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn one_default() -> TestResult {
    let expected = fs::read_to_string("tests/expected/one.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(ONE)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}
