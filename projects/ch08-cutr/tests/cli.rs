use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch08-cutr";
const CSV: &str = "tests/inputs/data.csv";
const TSV: &str = "tests/inputs/data.tsv";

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
fn requires_extract_option() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg(CSV)
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
    Ok(())
}

#[test]
fn csv_field_1() -> TestResult {
    let expected = fs::read_to_string("tests/expected/csv.f1.out")?;
    Command::cargo_bin(PRG)?
        .args(&[CSV, "-d", ",", "-f", "1"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn csv_field_1_3() -> TestResult {
    let expected = fs::read_to_string("tests/expected/csv.f1-3.out")?;
    Command::cargo_bin(PRG)?
        .args(&[CSV, "-d", ",", "-f", "1,3"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn tsv_field_2() -> TestResult {
    let expected = fs::read_to_string("tests/expected/tsv.f2.out")?;
    Command::cargo_bin(PRG)?
        .args(&[TSV, "-f", "2"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn bytes_1_5() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-b", "1-5"])
        .write_stdin("Hello World")
        .assert()
        .success()
        .stdout("Hello\n");
    Ok(())
}

#[test]
fn chars_7_11() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["-c", "7-11"])
        .write_stdin("Hello World")
        .assert()
        .success()
        .stdout("World\n");
    Ok(())
}
