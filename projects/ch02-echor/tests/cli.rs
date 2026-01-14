use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn dies_no_args() -> TestResult {
    // 인수 없이 실행하면 빈 줄 출력 (성공)
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.assert().success().stdout("\n");
    Ok(())
}

#[test]
fn runs() -> TestResult {
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.arg("hello").assert().success();
    Ok(())
}

#[test]
fn hello1() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello1.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.arg("Hello there")
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello1_no_newline() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello1.n.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["-n", "Hello there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello2() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello2.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["Hello", "there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn hello2_no_newline() -> TestResult {
    let expected = fs::read_to_string("tests/expected/hello2.n.txt")?;
    let mut cmd = Command::cargo_bin("ch02-echor")?;
    cmd.args(&["-n", "Hello", "there"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}
