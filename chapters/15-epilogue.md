# 에필로그: 여정의 끝, 새로운 시작

---

축하합니다! 여러분은 14개의 Unix 명령줄 도구를 Rust로 구현하면서 긴 여정을 완주했습니다. 이제 여러분은 단순히 Rust 문법을 아는 것이 아니라, 실제로 동작하는 프로그램을 만들 수 있는 Rust 프로그래머가 되었습니다.

## 우리가 배운 것들

### 핵심 Rust 개념

| 챕터 | 도구 | 핵심 개념 |
|------|------|----------|
| 1 | true/false | 프로젝트 구조, Cargo, 종료 코드 |
| 2 | echo | clap, 명령줄 파싱 |
| 3 | cat | Result, Option, BufRead |
| 4 | head | 바이트 vs 문자, UTF-8 |
| 5 | wc | 구조체, 이터레이터 |
| 6 | uniq | 클로저, 파일 쓰기 |
| 7 | find | walkdir, 정규표현식 |
| 8 | cut | 범위 파싱, CSV |
| 9 | grep | regex, 패턴 매칭 |
| 10 | comm | Peekable, Ordering |
| 11 | tail | Seek, 역방향 읽기 |
| 12 | fortune | 랜덤, 파일 파싱 |
| 13 | cal | chrono, 날짜 연산 |
| 14 | ls | 메타데이터, 권한 |

### 테스트 주도 개발 (TDD)

모든 챕터에서 우리는 테스트를 먼저 작성하고 코드를 구현했습니다:

1. **assert_cmd**: CLI 프로그램 테스트
2. **predicates**: 출력 검증
3. **tempfile**: 임시 파일 생성

```rust
#[test]
fn test_example() -> TestResult {
    Command::cargo_bin("my_program")?
        .arg("input.txt")
        .assert()
        .success()
        .stdout(predicate::str::contains("expected output"));
    Ok(())
}
```

### 에러 처리 패턴

```rust
type MyResult<T> = Result<T, Box<dyn Error>>;

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
```

---

## 다음 단계

### 프로젝트 아이디어

이 책에서 배운 기술을 활용할 수 있는 프로젝트들:

1. **간단한 셸 구현**: 파이프, 리다이렉션 지원
2. **파일 동기화 도구**: rsync 클론
3. **로그 분석기**: grep + awk의 조합
4. **백업 유틸리티**: tar + gzip 기능
5. **시스템 모니터**: top/htop 클론

### 추천 학습 자료

**공식 문서**
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)

**심화 학습**
- [Async Rust](https://rust-lang.github.io/async-book/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - unsafe Rust

**커뮤니티**
- [users.rust-lang.org](https://users.rust-lang.org/)
- [Reddit r/rust](https://reddit.com/r/rust)
- [Rust Discord](https://discord.gg/rust-lang)

### 유용한 크레이트

| 크레이트 | 용도 |
|----------|------|
| `serde` | 직렬화/역직렬화 |
| `tokio` | 비동기 런타임 |
| `anyhow` | 간편한 에러 처리 |
| `thiserror` | 커스텀 에러 타입 |
| `log` / `env_logger` | 로깅 |
| `reqwest` | HTTP 클라이언트 |

---

## 마무리 인사

프로그래밍은 끊임없이 배우는 여정입니다. 이 책은 그 여정의 작은 시작점일 뿐입니다. Rust 생태계는 빠르게 성장하고 있고, 여러분이 기여할 수 있는 부분도 많습니다.

기억하세요:
- **코드를 많이 작성하세요** - 책을 읽는 것만으로는 부족합니다
- **실패를 두려워하지 마세요** - 컴파일러가 여러분을 도와줄 것입니다
- **커뮤니티에 참여하세요** - Rust 커뮤니티는 친절하기로 유명합니다

행운을 빕니다! 🦀

---

## 전체 목차

1. [서론](00-introduction.md)
2. [Chapter 1: true/false](01-true-false.md)
3. [Chapter 2: echo](02-echo.md)
4. [Chapter 3: cat](03-cat.md)
5. [Chapter 4: head](04-head.md)
6. [Chapter 5: wc](05-wc.md)
7. [Chapter 6: uniq](06-uniq.md)
8. [Chapter 7: find](07-find.md)
9. [Chapter 8: cut](08-cut.md)
10. [Chapter 9: grep](09-grep.md)
11. [Chapter 10: comm](10-comm.md)
12. [Chapter 11: tail](11-tail.md)
13. [Chapter 12: fortune](12-fortune.md)
14. [Chapter 13: cal](13-cal.md)
15. [Chapter 14: ls](14-ls.md)

---

**끝**
