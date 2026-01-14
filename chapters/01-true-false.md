# Chapter 1: 위험한 진실 - true와 false

---

우리의 러스트 여정은 가장 간단한 프로그램에서 시작합니다. `true`와 `false`는 유닉스 세계에서 가장 단순한 프로그램이지만, 이를 통해 러스트 프로젝트의 기본 구조, 카고(Cargo)의 사용법, 통합 테스트 작성법, 그리고 프로그램 종료 코드의 의미를 배울 수 있습니다.

## 1.1 시작하기: 'Hello, World!'

모든 프로그래밍 언어의 전통에 따라, 먼저 "Hello, World!"를 출력하는 프로그램을 만들어 봅시다. 터미널을 열고 작업 디렉터리로 이동한 후 다음 명령을 실행합니다:

```bash
$ mkdir hello
$ cd hello
```

이제 `hello.rs`라는 파일을 만들고 다음 코드를 작성합니다:

```rust
// hello.rs
fn main() {
    println!("Hello, World!");
}
```

이 코드를 분석해 봅시다:

- `fn main()`: 함수를 정의합니다. `fn`은 function의 약자이고, `main`은 함수의 이름입니다. 러스트 프로그램은 항상 `main` 함수에서 시작합니다.
- `{ }`: 중괄호는 함수 본문의 시작과 끝을 나타냅니다.
- `println!`: 텍스트를 출력하고 줄 바꿈하는 매크로입니다. 느낌표(`!`)는 이것이 함수가 아니라 매크로임을 나타냅니다.
- `"Hello, World!"`: 문자열 리터럴입니다.
- `;`: 세미콜론은 문장의 끝을 나타냅니다.

### 컴파일하고 실행하기

러스트는 컴파일 언어입니다. 소스 코드를 실행하기 전에 기계어로 변환해야 합니다. `rustc` 컴파일러를 사용해서 컴파일합니다:

```bash
$ rustc hello.rs
```

에러가 없으면 현재 디렉터리에 `hello`(macOS/Linux) 또는 `hello.exe`(Windows) 실행 파일이 생성됩니다. 이 파일을 실행합니다:

```bash
$ ./hello
Hello, World!
```

축하합니다! 첫 번째 러스트 프로그램을 만들었습니다.

### 매크로란 무엇인가?

`println!`의 느낌표가 궁금하셨을 것입니다. 러스트에서 느낌표로 끝나는 것은 **매크로(macro)**입니다. 매크로는 컴파일 시점에 다른 코드로 확장되는 메타프로그래밍 기능입니다.

매크로와 함수의 차이점:
- 함수는 고정된 수의 인자를 받지만, 매크로는 가변 인자를 받을 수 있습니다.
- 함수는 런타임에 호출되지만, 매크로는 컴파일 시점에 확장됩니다.
- 매크로는 코드 자체를 생성할 수 있습니다.

`println!`이 매크로인 이유는 가변 개수의 인자를 받기 위해서입니다:

```rust
println!("Hello");                         // 인자 1개
println!("Hello, {}!", "World");           // 인자 2개
println!("{} + {} = {}", 1, 2, 3);         // 인자 4개
```

지금은 느낌표가 붙으면 매크로라는 것만 기억하면 됩니다. 매크로 작성법은 나중에 배울 기회가 있을 것입니다.

---

## 1.2 러스트 프로젝트 디렉터리 구성하기

실제 프로젝트에서는 `rustc`를 직접 사용하지 않습니다. 대신 **카고(Cargo)**라는 빌드 도구이자 패키지 관리자를 사용합니다. 카고는 다음을 처리합니다:

- 프로젝트 생성과 구성
- 코드 빌드 (컴파일)
- 의존성(외부 라이브러리) 관리
- 테스트 실행
- 문서 생성
- 패키지 배포

### 표준 프로젝트 구조

카고 프로젝트의 표준 구조는 다음과 같습니다:

```
project_name/
├── Cargo.toml         # 프로젝트 메타데이터와 의존성
├── Cargo.lock         # 의존성 버전 잠금 (자동 생성)
├── src/
│   ├── main.rs        # 바이너리 크레이트의 진입점
│   └── lib.rs         # 라이브러리 크레이트 (선택적)
├── tests/             # 통합 테스트
│   └── cli.rs
├── benches/           # 벤치마크 (선택적)
├── examples/          # 예제 코드 (선택적)
└── target/            # 빌드 산출물 (자동 생성)
```

### Cargo.toml 파일

`Cargo.toml`은 프로젝트의 설정 파일입니다. TOML(Tom's Obvious, Minimal Language) 형식을 사용합니다:

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2021"

[dependencies]
```

각 섹션의 의미:
- `[package]`: 프로젝트 메타데이터
  - `name`: 프로젝트 이름
  - `version`: 버전 (시맨틱 버저닝)
  - `edition`: 러스트 에디션 (2015, 2018, 2021)
- `[dependencies]`: 외부 크레이트 의존성

### 크레이트란?

러스트에서 **크레이트(crate)**는 컴파일의 단위입니다. 크레이트는 두 종류가 있습니다:

- **바이너리 크레이트**: 실행 파일로 컴파일되는 프로그램. `src/main.rs`가 진입점.
- **라이브러리 크레이트**: 다른 프로그램에서 사용할 수 있는 라이브러리. `src/lib.rs`가 진입점.

하나의 패키지에 여러 바이너리 크레이트와 하나의 라이브러리 크레이트를 포함할 수 있습니다.

---

## 1.3 카고로 프로젝트 만들고 실행하기

이제 본격적으로 우리의 첫 프로젝트를 시작합니다. `true` 프로그램의 러스트 버전을 만들 것입니다.

### 프로젝트 생성

먼저 프로젝트를 위한 디렉터리로 이동합니다. 이 책의 예제들은 `projects` 디렉터리에 저장한다고 가정합니다:

```bash
$ cd ~/Rust-Book/projects
$ cargo new ch01-truthy
     Created binary (application) `ch01-truthy` package
$ cd ch01-truthy
```

`cargo new` 명령은 새 프로젝트를 생성합니다. 생성된 구조를 확인해 봅시다:

```bash
$ tree
.
├── Cargo.toml
└── src
    └── main.rs

1 directory, 2 files
```

> **참고**: `tree` 명령이 없다면 `ls -la`나 `find .`를 사용하세요.
> macOS: `brew install tree`
> Ubuntu: `sudo apt install tree`

`Cargo.toml`의 내용을 확인합니다:

```toml
[package]
name = "ch01-truthy"
version = "0.1.0"
edition = "2021"

[dependencies]
```

`src/main.rs`의 내용을 확인합니다:

```rust
fn main() {
    println!("Hello, world!");
}
```

카고가 기본 "Hello, world!" 프로그램을 자동으로 생성해 주었습니다.

### 프로젝트 빌드와 실행

프로젝트를 빌드하려면 `cargo build` 명령을 사용합니다:

```bash
$ cargo build
   Compiling ch01-truthy v0.1.0 (/Users/user/Rust-Book/projects/ch01-truthy)
    Finished dev [unoptimized + debuginfo] target(s) in 0.50s
```

실행 파일은 `target/debug/` 디렉터리에 생성됩니다:

```bash
$ ./target/debug/ch01-truthy
Hello, world!
```

빌드와 실행을 한 번에 하려면 `cargo run`을 사용합니다:

```bash
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch01-truthy`
Hello, world!
```

두 번째 실행부터는 코드가 변경되지 않았으면 재컴파일하지 않고 바로 실행합니다.

### 릴리스 빌드

`cargo build`는 기본적으로 디버그 모드로 빌드합니다. 최적화된 릴리스 버전을 빌드하려면 `--release` 플래그를 사용합니다:

```bash
$ cargo build --release
   Compiling ch01-truthy v0.1.0 (/Users/user/Rust-Book/projects/ch01-truthy)
    Finished release [optimized] target(s) in 0.30s
```

릴리스 빌드는 `target/release/` 디렉터리에 생성됩니다. 릴리스 빌드는 디버그 빌드보다 컴파일 시간이 길지만, 실행 속도가 훨씬 빠릅니다.

| 빌드 모드 | 명령 | 출력 위치 | 최적화 | 디버그 정보 |
|-----------|------|-----------|--------|-------------|
| Debug | `cargo build` | `target/debug/` | 없음 | 포함 |
| Release | `cargo build --release` | `target/release/` | 최대 | 제거 |

### true 프로그램 이해하기

이제 우리가 구현할 `true` 프로그램을 살펴봅시다. `true`는 유닉스에서 가장 간단한 프로그램 중 하나입니다. 이 프로그램은 **아무것도 하지 않고** 성공적으로 종료합니다.

```bash
$ true
$ echo $?
0
```

`$?`는 마지막으로 실행된 명령의 종료 코드를 담고 있는 쉘 변수입니다. `true`는 종료 코드 `0`을 반환합니다. 유닉스에서 `0`은 성공을 의미합니다.

반대로 `false` 프로그램도 있습니다:

```bash
$ false
$ echo $?
1
```

`false`는 종료 코드 `1`을 반환합니다. `0`이 아닌 값은 실패나 에러를 의미합니다.

### true 프로그램 구현하기

`src/main.rs`를 다음과 같이 수정합니다:

```rust
fn main() {
}
```

네, 이게 전부입니다! `main` 함수가 아무것도 하지 않고 정상적으로 종료하면, 프로그램의 종료 코드는 자동으로 `0`이 됩니다.

실행해서 확인해 봅시다:

```bash
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch01-truthy`
$ echo $?
0
```

종료 코드가 `0`입니다. 우리의 `true` 프로그램이 완성되었습니다!

### false 프로그램 구현하기

이제 `false`를 구현해 봅시다. 러스트에서 프로그램의 종료 코드를 지정하려면 `std::process::exit` 함수를 사용합니다:

```rust
fn main() {
    std::process::exit(1);
}
```

또는 `use` 문으로 함수를 가져와서 사용할 수 있습니다:

```rust
use std::process::exit;

fn main() {
    exit(1);
}
```

실행해서 확인합니다:

```bash
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/ch01-truthy`
$ echo $?
1
```

종료 코드가 `1`입니다.

### 두 프로그램을 하나의 프로젝트에서 만들기

현재 프로젝트에서 `true`와 `false` 두 프로그램을 모두 만들어 봅시다. 카고는 하나의 프로젝트에서 여러 바이너리를 지원합니다.

먼저 `src/bin/` 디렉터리를 만들고 각 프로그램을 위한 파일을 생성합니다:

```bash
$ mkdir -p src/bin
```

`src/bin/true.rs`:

```rust
fn main() {
}
```

`src/bin/false.rs`:

```rust
fn main() {
    std::process::exit(1);
}
```

이제 각 프로그램을 개별적으로 실행할 수 있습니다:

```bash
$ cargo run --bin true
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/true`
$ echo $?
0

$ cargo run --bin false
    Finished dev [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/false`
$ echo $?
1
```

프로젝트 구조는 이제 다음과 같습니다:

```
ch01-truthy/
├── Cargo.toml
└── src
    ├── bin
    │   ├── true.rs
    │   └── false.rs
    └── main.rs
```

> **참고**: `src/main.rs`는 기본 바이너리로 남아 있습니다. 삭제하거나 `src/bin/`으로 옮겨도 됩니다.

---

## 1.4 통합 테스트 작성하고 실행하기

프로그램이 제대로 동작하는지 확인하려면 테스트가 필요합니다. 러스트는 테스트를 일급 시민으로 지원합니다. 테스트에는 두 종류가 있습니다:

- **단위 테스트(Unit Test)**: 개별 함수나 모듈을 테스트. 보통 같은 파일에 작성.
- **통합 테스트(Integration Test)**: 프로그램 전체를 외부에서 테스트. `tests/` 디렉터리에 작성.

CLI 프로그램의 경우, 통합 테스트가 더 적합합니다. 프로그램을 실제로 실행하고 출력과 종료 코드를 확인합니다.

### 테스트 디렉터리 생성

```bash
$ mkdir tests
```

### 첫 번째 테스트 작성

`tests/cli.rs` 파일을 생성하고 다음 코드를 작성합니다:

```rust
use std::process::Command;

#[test]
fn true_ok() {
    let mut cmd = Command::new("true");
    let status = cmd.status().expect("failed to execute process");
    assert!(status.success());
}
```

이 코드를 분석해 봅시다:

- `use std::process::Command`: 외부 프로세스를 실행하기 위한 타입을 가져옵니다.
- `#[test]`: 이 함수가 테스트임을 나타내는 속성(attribute)입니다.
- `Command::new("true")`: "true"라는 프로그램을 실행할 준비를 합니다.
- `cmd.status()`: 프로그램을 실행하고 종료 상태를 반환합니다.
- `.expect("...")`: `Result`가 `Err`면 패닉을 발생시키고, `Ok`면 값을 추출합니다.
- `assert!(status.success())`: 종료 상태가 성공(코드 0)인지 확인합니다.

테스트를 실행해 봅시다:

```bash
$ cargo test
   Compiling ch01-truthy v0.1.0 (/Users/user/Rust-Book/projects/ch01-truthy)
    Finished test [unoptimized + debuginfo] target(s) in 0.50s
     Running unittests src/main.rs (target/debug/deps/ch01_truthy-...)

running 0 tests

test result: ok. 0 passed; 0 filtered out; finished in 0.00s

     Running tests/cli.rs (target/debug/deps/cli-...)

running 1 test
test true_ok ... ok

test result: ok. 1 passed; 0 filtered out; finished in 0.01s
```

테스트가 통과했습니다! 하지만 잠깐, 이 테스트는 시스템의 `true` 명령을 테스트한 것입니다. 우리가 만든 프로그램을 테스트해야 합니다.

### 우리 프로그램 테스트하기

우리가 만든 바이너리를 테스트하려면 해당 바이너리의 경로를 지정해야 합니다. 카고는 `CARGO_BIN_EXE_<name>` 환경 변수를 통해 바이너리 경로를 제공합니다.

```rust
use std::process::Command;

#[test]
fn true_ok() {
    // 우리가 만든 true 바이너리의 경로
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_true"));
    let status = cmd.status().expect("failed to execute process");
    assert!(status.success());
}

#[test]
fn false_not_ok() {
    // 우리가 만든 false 바이너리의 경로
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_false"));
    let status = cmd.status().expect("failed to execute process");
    assert!(!status.success());
}
```

`env!` 매크로는 컴파일 시점에 환경 변수의 값을 가져옵니다. 카고가 테스트를 빌드할 때 이 환경 변수를 설정해 줍니다.

테스트를 실행합니다:

```bash
$ cargo test
   Compiling ch01-truthy v0.1.0 (/Users/user/Rust-Book/projects/ch01-truthy)
    Finished test [unoptimized + debuginfo] target(s) in 0.50s
     Running tests/cli.rs (target/debug/deps/cli-...)

running 2 tests
test false_not_ok ... ok
test true_ok ... ok

test result: ok. 2 passed; 0 filtered out; finished in 0.01s
```

두 테스트 모두 통과했습니다!

---

## 1.4.1 프로젝트 의존성 추가하기

테스트 코드를 더 깔끔하게 작성하기 위해 외부 크레이트를 사용해 봅시다. `assert_cmd`는 CLI 프로그램을 테스트하기 위한 크레이트입니다.

### Cargo.toml에 의존성 추가

`Cargo.toml`을 열고 `[dev-dependencies]` 섹션을 추가합니다:

```toml
[package]
name = "ch01-truthy"
version = "0.1.0"
edition = "2021"

[dependencies]

[dev-dependencies]
assert_cmd = "2"
```

`[dev-dependencies]`는 개발 중(테스트, 벤치마크 등)에만 필요한 의존성입니다. 최종 바이너리에는 포함되지 않습니다.

### cargo add 사용하기

명령줄에서 의존성을 추가할 수도 있습니다:

```bash
$ cargo add assert_cmd --dev
    Updating crates.io index
      Adding assert_cmd v2.0.12 to dev-dependencies.
```

`--dev` 플래그는 `[dev-dependencies]`에 추가합니다.

### 의존성 버전 표기법

`Cargo.toml`에서 버전을 지정하는 방법은 여러 가지입니다:

| 표기 | 의미 |
|------|------|
| `"2"` | `>=2.0.0, <3.0.0` (주 버전 호환) |
| `"2.1"` | `>=2.1.0, <3.0.0` |
| `"2.1.3"` | `>=2.1.3, <3.0.0` |
| `"=2.1.3"` | 정확히 2.1.3 |
| `">=2.1.3"` | 2.1.3 이상 |
| `"2.1.*"` | `>=2.1.0, <2.2.0` |

시맨틱 버저닝(Semantic Versioning)에 따르면:
- **주 버전(Major)**: 호환되지 않는 API 변경
- **부 버전(Minor)**: 하위 호환되는 기능 추가
- **수 버전(Patch)**: 하위 호환되는 버그 수정

대부분의 경우 `"2"`처럼 주 버전만 지정하면 됩니다.

### assert_cmd로 테스트 개선하기

이제 `assert_cmd`를 사용해서 테스트를 개선해 봅시다. `tests/cli.rs`를 수정합니다:

```rust
use assert_cmd::Command;

#[test]
fn true_ok() {
    let mut cmd = Command::cargo_bin("true").unwrap();
    cmd.assert().success();
}

#[test]
fn false_not_ok() {
    let mut cmd = Command::cargo_bin("false").unwrap();
    cmd.assert().failure();
}
```

훨씬 깔끔해졌습니다!

- `Command::cargo_bin("true")`: 현재 프로젝트의 "true" 바이너리를 찾습니다.
- `.unwrap()`: `Result`에서 값을 추출합니다. 실패하면 패닉.
- `.assert()`: 명령을 실행하고 결과를 검증할 수 있는 객체를 반환합니다.
- `.success()` / `.failure()`: 종료 코드가 0인지 아닌지 검증합니다.

테스트를 실행합니다:

```bash
$ cargo test
   Compiling ch01-truthy v0.1.0 (/Users/user/Rust-Book/projects/ch01-truthy)
    Finished test [unoptimized + debuginfo] target(s) in 1.50s
     Running tests/cli.rs (target/debug/deps/cli-...)

running 2 tests
test false_not_ok ... ok
test true_ok ... ok

test result: ok. 2 passed; 0 filtered out; finished in 0.01s
```

---

## 1.4.2 프로그램 종료값 이해하기

프로그램의 종료 코드(exit code, exit status)는 프로그램이 어떻게 종료되었는지를 나타내는 숫자입니다.

### 종료 코드의 의미

유닉스/POSIX 표준에서:
- **0**: 성공
- **1-255**: 실패 또는 에러

각 숫자의 구체적인 의미는 프로그램마다 다릅니다. 하지만 몇 가지 관례가 있습니다:

| 코드 | 의미 |
|------|------|
| 0 | 성공 |
| 1 | 일반적인 에러 |
| 2 | 명령줄 사용법 에러 |
| 126 | 실행 권한 없음 |
| 127 | 명령을 찾을 수 없음 |
| 128+N | 시그널 N에 의해 종료 |
| 130 | Ctrl+C (SIGINT, 128+2) |
| 137 | SIGKILL (128+9) |

### 쉘에서 종료 코드 사용하기

쉘 스크립트에서 종료 코드는 조건문에 사용됩니다:

```bash
if true; then
    echo "true succeeded"
fi

if ! false; then
    echo "false failed (as expected)"
fi
```

`&&`(AND)와 `||`(OR) 연산자도 종료 코드를 기반으로 동작합니다:

```bash
# 첫 번째가 성공하면 두 번째 실행
true && echo "This runs"

# 첫 번째가 실패하면 두 번째 실행
false || echo "This also runs"

# 첫 번째가 성공하면 두 번째 실행 안 함
true || echo "This doesn't run"

# 첫 번째가 실패하면 두 번째 실행 안 함
false && echo "This doesn't run either"
```

### 러스트에서 종료 코드 설정하기

러스트에서 종료 코드를 설정하는 방법은 여러 가지입니다:

**방법 1: 그냥 반환 (종료 코드 0)**

```rust
fn main() {
    // 아무것도 안 하면 종료 코드 0
}
```

**방법 2: std::process::exit**

```rust
use std::process::exit;

fn main() {
    exit(42);  // 종료 코드 42
}
```

**방법 3: main 함수에서 Result 반환**

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ok(())를 반환하면 종료 코드 0
    // Err를 반환하면 종료 코드 1
    Ok(())
}
```

**방법 4: ExitCode 타입 사용 (Rust 1.61+)**

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(42)
}
```

이 책에서는 주로 방법 2와 3을 사용합니다.

### Result 타입 이해하기

`Result<T, E>`는 러스트에서 에러를 처리하는 핵심 타입입니다:

```rust
enum Result<T, E> {
    Ok(T),    // 성공, 값 T를 포함
    Err(E),   // 실패, 에러 E를 포함
}
```

`Result`를 처리하는 방법들:

```rust
fn might_fail() -> Result<i32, String> {
    Ok(42)
}

fn main() {
    // 방법 1: match 사용
    match might_fail() {
        Ok(value) => println!("성공: {}", value),
        Err(error) => println!("실패: {}", error),
    }

    // 방법 2: unwrap (실패하면 패닉)
    let value = might_fail().unwrap();

    // 방법 3: expect (실패하면 메시지와 함께 패닉)
    let value = might_fail().expect("might_fail이 실패함");

    // 방법 4: unwrap_or (실패하면 기본값 사용)
    let value = might_fail().unwrap_or(0);

    // 방법 5: ? 연산자 (에러를 상위로 전파)
    // main이 Result를 반환할 때만 사용 가능
}
```

`?` 연산자는 에러 처리를 간결하게 만들어 줍니다:

```rust
fn read_number_from_file() -> Result<i32, std::io::Error> {
    let content = std::fs::read_to_string("number.txt")?;  // 에러면 즉시 반환
    let number = content.trim().parse()?;  // 에러면 즉시 반환
    Ok(number)
}
```

---

## 1.4.3 프로그램 출력 테스트하기

`true`와 `false`는 출력이 없지만, 대부분의 프로그램은 출력을 생성합니다. 출력을 테스트하는 방법을 알아봅시다.

### 표준 출력 테스트

`assert_cmd`를 사용하면 프로그램의 출력을 쉽게 테스트할 수 있습니다. 먼저 출력이 있는 프로그램을 만들어 봅시다.

`src/bin/hello.rs`:

```rust
fn main() {
    println!("Hello, World!");
}
```

테스트를 추가합니다:

```rust
use assert_cmd::Command;

#[test]
fn hello_output() {
    let mut cmd = Command::cargo_bin("hello").unwrap();
    cmd.assert()
        .success()
        .stdout("Hello, World!\n");
}
```

`.stdout("...")`은 표준 출력이 정확히 일치하는지 확인합니다.

### predicates 크레이트로 유연한 검증

정확한 문자열 비교 외에도 다양한 조건을 검증하고 싶을 때 `predicates` 크레이트를 사용합니다.

`Cargo.toml`에 추가:

```toml
[dev-dependencies]
assert_cmd = "2"
predicates = "3"
```

또는:

```bash
$ cargo add predicates --dev
```

테스트에서 사용:

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn hello_contains_hello() {
    let mut cmd = Command::cargo_bin("hello").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Hello"));
}

#[test]
fn hello_starts_with_hello() {
    let mut cmd = Command::cargo_bin("hello").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::starts_with("Hello"));
}
```

`predicates`가 제공하는 유용한 검증자들:

| 검증자 | 설명 |
|--------|------|
| `predicate::str::contains("text")` | 문자열 포함 |
| `predicate::str::starts_with("text")` | 문자열로 시작 |
| `predicate::str::ends_with("text")` | 문자열로 끝남 |
| `predicate::str::is_empty()` | 빈 문자열 |
| `predicate::str::is_match("regex")` | 정규식 매칭 |
| `predicate::eq("text")` | 정확히 일치 |

### 표준 에러 테스트

표준 에러(stderr)도 같은 방식으로 테스트할 수 있습니다:

```rust
#[test]
fn error_message() {
    let mut cmd = Command::cargo_bin("my_program").unwrap();
    cmd.arg("--invalid-option")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}
```

---

## 1.4.4 프로그램을 이어주는 종료값

종료 코드는 프로그램들을 파이프라인으로 연결할 때 중요합니다.

### 파이프라인과 종료 코드

유닉스 쉘에서 프로그램들을 `|`로 연결하면 파이프라인이 됩니다:

```bash
$ cat file.txt | grep "pattern" | wc -l
```

파이프라인의 종료 코드는 기본적으로 마지막 명령의 종료 코드입니다:

```bash
$ false | true
$ echo $?
0    # true의 종료 코드

$ true | false
$ echo $?
1    # false의 종료 코드
```

### set -o pipefail

`pipefail` 옵션을 설정하면 파이프라인 중 하나라도 실패하면 전체가 실패합니다:

```bash
$ set -o pipefail
$ false | true
$ echo $?
1    # false가 실패했으므로 1
```

### 조건부 실행

종료 코드를 이용한 조건부 실행:

```bash
# 파일이 존재하면 삭제
test -f temp.txt && rm temp.txt

# 디렉터리가 없으면 생성
test -d logs || mkdir logs

# 빌드 성공하면 테스트 실행
cargo build && cargo test

# 여러 조건 조합
cargo build && cargo test && echo "All passed!" || echo "Something failed"
```

이런 패턴은 CI/CD 스크립트나 Makefile에서 자주 사용됩니다.

---

## 요약

이번 장에서 배운 내용을 정리합니다.

### 러스트 기초

- `fn main()`은 프로그램의 진입점입니다.
- `println!`은 출력 매크로입니다.
- `use`로 모듈에서 항목을 가져옵니다.
- 세미콜론(`;`)은 문장의 끝을 나타냅니다.

### 카고(Cargo)

| 명령 | 설명 |
|------|------|
| `cargo new <name>` | 새 프로젝트 생성 |
| `cargo build` | 프로젝트 빌드 |
| `cargo run` | 빌드 후 실행 |
| `cargo test` | 테스트 실행 |
| `cargo add <crate>` | 의존성 추가 |

### 프로젝트 구조

```
project/
├── Cargo.toml          # 프로젝트 설정
├── src/
│   ├── main.rs         # 메인 바이너리
│   └── bin/            # 추가 바이너리
│       ├── true.rs
│       └── false.rs
└── tests/
    └── cli.rs          # 통합 테스트
```

### 테스트

- `#[test]` 속성으로 테스트 함수를 표시합니다.
- `assert!`, `assert_eq!`, `assert_ne!`로 검증합니다.
- `assert_cmd`와 `predicates` 크레이트로 CLI 테스트를 작성합니다.

### 종료 코드

- 0: 성공
- 1-255: 실패
- `std::process::exit(code)`로 종료 코드 설정
- `$?`로 쉘에서 종료 코드 확인

### 다음 장 미리보기

다음 장에서는 `echo` 명령을 구현합니다. 명령줄 인수를 파싱하고, `clap` 크레이트를 사용하는 방법을 배웁니다.

---

## 한 걸음 더 나아가기

이번 장의 내용을 더 깊이 이해하고 싶다면 다음 과제에 도전해 보세요.

### 과제 1: 종료 코드 출력하기

`exitcode`라는 프로그램을 만들어서 종료 코드를 인자로 받고, 해당 코드로 종료하도록 구현해 보세요:

```bash
$ ./exitcode 42
$ echo $?
42
```

힌트: 명령줄 인자는 `std::env::args()`로 접근할 수 있습니다.

### 과제 2: 테스트 추가하기

`exitcode` 프로그램에 대한 테스트를 작성해 보세요. 다음 케이스를 테스트합니다:
- 인자 없이 실행하면 에러 메시지 출력 후 종료 코드 1
- 유효한 숫자를 인자로 주면 해당 코드로 종료
- 숫자가 아닌 인자를 주면 에러 메시지 출력

### 과제 3: maybe 프로그램

`maybe`라는 프로그램을 만들어서 무작위로 성공(0) 또는 실패(1)를 반환하도록 구현해 보세요.

힌트: `rand` 크레이트를 사용하거나, 현재 시간의 밀리초를 이용할 수 있습니다.

### 과제 4: 실제 true/false와 비교하기

시스템의 `true`와 `false` 명령의 소스 코드를 찾아보세요:
- GNU coreutils: https://github.com/coreutils/coreutils
- macOS: `man true`로 매뉴얼 확인

실제 구현과 우리의 구현을 비교해 보세요. 차이점이 있나요?

### 과제 5: 도움말 추가하기

`--help` 옵션을 추가해서 도움말을 출력하도록 구현해 보세요:

```bash
$ ./true --help
true - exit with a status code indicating success

USAGE:
    true

$ ./false --help
false - exit with a status code indicating failure

USAGE:
    false
```

힌트: 다음 장에서 배울 `clap` 크레이트를 미리 사용해 볼 수 있습니다.

---

## 연습 문제 해답

### 과제 1 해답

`src/bin/exitcode.rs`:

```rust
use std::env;
use std::process::exit;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <exit_code>", args[0]);
        exit(1);
    }

    match args[1].parse::<i32>() {
        Ok(code) => exit(code),
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number", args[1]);
            exit(1);
        }
    }
}
```

### 과제 2 해답

`tests/cli.rs`에 추가:

```rust
#[test]
fn exitcode_no_args() {
    let mut cmd = Command::cargo_bin("exitcode").unwrap();
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn exitcode_valid_number() {
    let mut cmd = Command::cargo_bin("exitcode").unwrap();
    cmd.arg("42")
        .assert()
        .code(42);
}

#[test]
fn exitcode_invalid_arg() {
    let mut cmd = Command::cargo_bin("exitcode").unwrap();
    cmd.arg("not_a_number")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a valid number"));
}
```

### 과제 3 해답

`src/bin/maybe.rs`:

```rust
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_millis();

    std::process::exit((now % 2) as i32);
}
```

또는 `rand` 크레이트 사용:

```rust
use rand::Rng;

fn main() {
    let exit_code = rand::thread_rng().gen_range(0..=1);
    std::process::exit(exit_code);
}
```

---

[다음 장: Chapter 2 - 메아리 테스트: echo](02-echo.md)
