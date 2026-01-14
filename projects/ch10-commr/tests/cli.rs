use assert_cmd::Command;
use predicates::prelude::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch10-commr";
const FILE1: &str = "tests/inputs/file1.txt";
const FILE2: &str = "tests/inputs/file2.txt";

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
fn comm_default() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&[FILE1, FILE2])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.contains("apple"));
    assert!(stdout.contains("banana"));
    Ok(())
}

#[test]
fn comm_12() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-12", FILE1, FILE2])
        .assert()
        .success()
        .stdout("banana\n");
    Ok(())
}

#[test]
fn comm_23() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["-23", FILE1, FILE2])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.contains("apple"));
    assert!(stdout.contains("cherry"));
    assert!(!stdout.contains("banana"));
    Ok(())
}
