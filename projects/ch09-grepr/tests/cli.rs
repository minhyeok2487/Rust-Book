use assert_cmd::Command;
use predicates::prelude::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch09-grepr";
const BUSTLE: &str = "tests/inputs/bustle.txt";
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
fn invalid_pattern() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg("[invalid")
        .assert()
        .failure();
    Ok(())
}

#[test]
fn bustle_the() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["The", BUSTLE])
        .assert()
        .success()
        .stdout(predicate::str::contains("The bustle in a house"));
    Ok(())
}

#[test]
fn bustle_the_i() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["-i", "the", BUSTLE])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.lines().count() > 1);
    Ok(())
}

#[test]
fn bustle_count() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-c", "the", BUSTLE])
        .assert()
        .success()
        .stdout("1\n");
    Ok(())
}

#[test]
fn bustle_invert() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["-v", "The", BUSTLE])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(!stdout.contains("The bustle"));
    Ok(())
}

#[test]
fn empty_file() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["pattern", EMPTY])
        .assert()
        .success()
        .stdout("");
    Ok(())
}
