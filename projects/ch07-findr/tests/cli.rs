use assert_cmd::Command;
use predicates::prelude::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRG: &str = "ch07-findr";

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
fn find_all() -> TestResult {
    Command::cargo_bin(PRG)?
        .arg("tests/inputs")
        .assert()
        .success()
        .stdout(predicate::str::contains("tests/inputs/f.txt"))
        .stdout(predicate::str::contains("tests/inputs/a/a.txt"));
    Ok(())
}

#[test]
fn find_type_f() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-t", "f"])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.contains("f.txt"));
    assert!(stdout.contains("g.csv"));
    assert!(stdout.contains("a.txt"));
    assert!(!stdout.lines().any(|line| {
        let line = line.trim();
        line == "tests/inputs" || line == "tests/inputs/a" || line == "tests/inputs/d"
    }));

    Ok(())
}

#[test]
fn find_type_d() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-t", "d"])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.contains("tests/inputs"));
    assert!(stdout.contains("tests/inputs/a"));
    assert!(stdout.contains("tests/inputs/d"));
    assert!(!stdout.contains(".txt"));
    assert!(!stdout.contains(".csv"));

    Ok(())
}

#[test]
fn find_name_txt() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-n", r"\.txt$"])
        .assert()
        .success()
        .stdout(predicate::str::contains("f.txt"))
        .stdout(predicate::str::contains("a.txt"))
        .stdout(predicate::str::contains("d.txt"));
    Ok(())
}

#[test]
fn find_name_csv() -> TestResult {
    Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-n", r"\.csv$"])
        .assert()
        .success()
        .stdout(predicate::str::contains("g.csv"))
        .stdout(predicate::str::contains("b.csv"));
    Ok(())
}

#[test]
fn find_type_f_name_txt() -> TestResult {
    let output = Command::cargo_bin(PRG)?
        .args(&["tests/inputs", "-t", "f", "-n", r"\.txt$"])
        .assert()
        .success();

    let stdout = String::from_utf8(output.get_output().stdout.clone())?;
    assert!(stdout.contains("f.txt"));
    assert!(stdout.contains("a.txt"));
    assert!(stdout.contains("d.txt"));
    assert!(!stdout.contains(".csv"));

    Ok(())
}
