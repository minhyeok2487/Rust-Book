# 커맨드라인 러스트

**cat, grep, ls 등 14가지 유용한 CLI 도구를 클론 코딩하며 배우는 러스트 활용**

---

## 소개

이 책은 실제 유닉스/리눅스 명령줄 도구를 러스트로 직접 구현하면서 러스트 프로그래밍을 배우는 실전 학습서입니다. 단순히 문법을 암기하는 것이 아니라, 실제로 동작하는 프로그램을 만들면서 러스트의 핵심 개념을 자연스럽게 익힐 수 있습니다.

### 대상 독자

- 다른 프로그래밍 언어 경험이 있는 개발자
- 러스트를 실전 프로젝트를 통해 배우고 싶은 분
- CLI 도구 개발에 관심이 있는 분
- 시스템 프로그래밍에 관심이 있는 분

### 이 책에서 다루는 내용

- 러스트 프로젝트 구성과 카고(Cargo) 사용법
- 명령줄 인수 파싱 (clap 크레이트)
- 파일 입출력과 에러 처리
- 이터레이터와 함수형 프로그래밍
- 정규 표현식과 텍스트 처리
- 테스트 작성과 TDD 방법론
- 성능 최적화와 벤치마킹

---

## 목차

### 시작하기 전에

- [시작하며](chapters/00-introduction.md)

### Part 1: 기초 다지기 (Chapter 1-5)

| 챕터 | 제목 | 구현 도구 | 핵심 개념 |
|------|------|----------|----------|
| [Chapter 1](chapters/01-true-false.md) | 위험한 진실 | `true`, `false` | 프로젝트 구조, 카고, 통합 테스트 |
| [Chapter 2](chapters/02-echo.md) | 메아리 테스트 | `echo` | clap, 명령줄 파싱, derive 매크로 |
| [Chapter 3](chapters/03-cat.md) | 캣워크 위에서 | `cat` | Result, Option, BufReader, 파일 I/O |
| [Chapter 4](chapters/04-head.md) | 두통 | `head` | 바이트 vs 문자, Take trait, 인코딩 |
| [Chapter 5](chapters/05-wc.md) | 어머니께 전할 말 | `wc` | 반복자, 형식화 출력, 구조체 |

### Part 2: 실력 키우기 (Chapter 6-10)

| 챕터 | 제목 | 구현 도구 | 핵심 개념 |
|------|------|----------|----------|
| [Chapter 6](chapters/06-uniq.md) | 유일무이의 소굴 | `uniq` | 파일 쓰기, 중복 처리, 테스트 |
| [Chapter 7](chapters/07-find.md) | 주운 사람이 임자 | `find` | walkdir, 재귀, 파일 타입, 정규식 |
| [Chapter 8](chapters/08-cut.md) | 면도와 이발 | `cut` | 범위 파싱, CSV, 필드 추출 |
| [Chapter 9](chapters/09-grep.md) | 잭 더 그레퍼 | `grep` | regex, 패턴 매칭, 멀티파일 검색 |
| [Chapter 10](chapters/10-comm.md) | 보스턴 커먼 | `comm` | 정렬된 파일 비교, 이터레이터 |

### Part 3: 고급 주제 (Chapter 11-14)

| 챕터 | 제목 | 구현 도구 | 핵심 개념 |
|------|------|----------|----------|
| [Chapter 11](chapters/11-tail.md) | 테일러 스위프트 | `tail` | seek, 역방향 읽기, 벤치마킹 |
| [Chapter 12](chapters/12-fortune.md) | 행운아 | `fortune` | 랜덤, 파일 포맷 파싱, 필터링 |
| [Chapter 13](chapters/13-cal.md) | 라스칼리 | `cal` | chrono, 날짜 연산, 텍스트 정렬 |
| [Chapter 14](chapters/14-ls.md) | 엘에스 섬 | `ls` | 파일 메타데이터, 권한, 심볼릭 링크 |

### 마무리

- [에필로그](chapters/15-epilogue.md)

---

## 프로젝트 구조

```
Rust-Book/
├── README.md                 # 이 파일
├── chapters/                 # 마크다운 문서
│   ├── 00-introduction.md
│   ├── 01-true-false.md
│   ├── 02-echo.md
│   ├── ...
│   └── 15-epilogue.md
└── projects/                 # 실습 코드
    ├── ch01-truthy/
    ├── ch02-echor/
    ├── ch03-catr/
    ├── ch04-headr/
    ├── ch05-wcr/
    ├── ch06-uniqr/
    ├── ch07-findr/
    ├── ch08-cutr/
    ├── ch09-grepr/
    ├── ch10-commr/
    ├── ch11-tailr/
    ├── ch12-fortuner/
    ├── ch13-calr/
    └── ch14-lsr/
```

---

## 사전 준비

### 러스트 설치

```bash
# rustup 설치 (macOS, Linux)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 설치 확인
rustc --version
cargo --version
```

### 권장 개발 환경

- **에디터**: VS Code + rust-analyzer 확장
- **터미널**: 유닉스 계열 터미널 (macOS Terminal, Linux Terminal, WSL)
- **러스트 버전**: 1.70.0 이상 권장

---

## 학습 방법

1. **순서대로 진행하세요**: 각 챕터는 이전 챕터의 개념을 기반으로 합니다.
2. **직접 코딩하세요**: 예제 코드를 복사하지 말고 직접 타이핑하세요.
3. **테스트를 실행하세요**: 각 단계마다 테스트를 실행하여 진행 상황을 확인하세요.
4. **실험하세요**: "한 걸음 더 나아가기" 섹션의 과제에 도전하세요.

---

## 사용하는 크레이트

| 크레이트 | 용도 |
|----------|------|
| `clap` | 명령줄 인수 파싱 |
| `assert_cmd` | CLI 통합 테스트 |
| `predicates` | 테스트 단언문 |
| `walkdir` | 디렉터리 재귀 탐색 |
| `regex` | 정규 표현식 |
| `csv` | CSV 파일 파싱 |
| `chrono` | 날짜/시간 처리 |
| `rand` | 난수 생성 |

---

## 라이선스

이 책의 내용은 학습 목적으로 자유롭게 사용할 수 있습니다.
