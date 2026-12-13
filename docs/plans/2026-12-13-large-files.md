# 큰 파일의 책임과 분리 후보

2026-12-13, `theand-fork`의 `3ae09ca`. 시작 시 인덱스와 작업 트리는 깨끗했다. **먼저 검토할 곳은 Vision 문자 영역 검출이다.** 좌표 변환과 요청 실행을 한 파일에서 읽을 수 있고 기존 호출 경로를 유지할 수 있다. 분리 여부는 결정하지 않았다.

## 조사 범위

`git ls-files -z --cached --others --exclude-standard`의 고유 경로 162개 중 Rust, Swift, C와 헤더, 셸, Python, 사이트 HTML·CSS·JS를 바이트와 물리 줄로 집계했다. 숨김 경로, 테스트, 예제와 녹화 코드도 포함했다. 심링크 대상, 빌드·생성물, 문서와 보고서 HTML, 설정, 미디어는 제외했다. 읽기 실패는 없었다. 500줄 이상인 파일 9개 중 8개가 앱과 CLI 코드이고 하나가 사이트 CSS다.

표에서 본문과 테스트는 공백과 주석을 포함한다. Rust의 첫 파일 끝 테스트 구간부터 나눴다. `app.rs`는 테스트용 `sample_app`도 포함한다. 변경 수는 이 커밋까지 최근 70개 커밋에서 해당 경로가 등장한 횟수다. 아카이브와 기존 계획, 분리 이력에서 같은 미완 작업이 있는지 함께 확인했다.

| 파일 | 줄 / 바이트 | 본문 / 테스트 줄, 변경 수 | 지금 함께 읽는 책임과 판단 | 호출과 검증 |
|---|---:|---:|---|---|
| [candy-core/lib.rs](../../crates/candy-core/src/lib.rs) | 885 / 32305 | 664 / 221, 3회 | 편집과 원본 식별, 저장이 공존한다. 저장 정책의 소유 범위가 [기존 계획](2026-11-23-export-format-policy.md)에 걸려 있어 보류한다. 파일 교체 순서는 그대로 둔다. | CLI·FFI·macOS 저장 경로와 save_options, 권한 보존 시험 |
| [terminal.rs](../../crates/candy/src/terminal.rs) | 843 / 31976 | 566 / 277, 4회 | 차순위. 터미널 지원 판정과 이미지 송신은 실패 처리 방식이 다르다. 탐지 부분만 하위 파일로 옮길 수 있다. | CLI 자동 표시와 브라우저의 지원 판정, 터미널 단위 시험 13개와 가상 터미널 시험 |
| [browse/view.rs](../../crates/candy/src/browse/view.rs) | 839 / 29242 | 380 / 459, 9회 | 테스트가 절반 이상이다. 제목·목록·상태의 같은 프레임 배치를 나누면 크기 계산을 쫓기 어려워져 유지한다. | 브라우저 draw, 격자와 도움말의 렌더링 시험 9개 |
| [candy-ffi/lib.rs](../../crates/candy-ffi/src/lib.rs) | 788 / 25978 | 471 / 317, 0회 | C 진입점과 해제 함수, 포인터 검증을 한곳에서 추적한다. 가시성 확대와 소유권 검토 비용 때문에 유지한다. | Swift와 C 헤더, 단위 시험 8개, EngineTests |
| [candy-macos/lib.rs](../../crates/candy-macos/src/lib.rs) | 786 / 30104 | 674 / 112, 3회 | 우선 검토. Image I/O 저장 코드를 사이에 두고 Vision 사각형 변환과 요청 실행이 떨어져 있다. | CLI·FFI·OCR 예제, 좌표와 빈 화면 시험, formats_and_ocr |
| [EditorWindow.swift](../../macos/Sources/CandyKit/EditorWindow.swift) | 770 / 31796 | 770 / 0, 1회 | 조작과 저장·닫기 흐름이 창 내부의 잠금과 완료 콜백을 공유한다. 단순 파일 분리로 private 범위를 넓히지 않는다. | Application, DocumentSession, EngineTests, 종료 취소 확인 |
| [browse/app.rs](../../crates/candy/src/browse/app.rs) | 709 / 24575 | 374 / 335, 9회 | 탐색·화면 전환이 동일한 선택과 세대를 갱신한다. 테스트 8개와 공용 표본이 길이를 키웠다. 유지한다. | 이벤트 루프와 view·loader 테스트의 sample_app 경로 |
| [style.css](../../site/assets/style.css) | 699 / 11647 | 699 / 0, 1회 | 공통 스타일 뒤에 폭별 규칙과 동작 감소 규칙을 둔다. 세 언어가 같은 파일을 읽는다. 로딩과 적용 순서를 늘릴 이점이 작다. | 영어·한국어·일본어 페이지와 미디어 쿼리 확인 |
| [browse/mod.rs](../../crates/candy/src/browse/mod.rs) | 631 / 22439 | 601 / 30, 11회 | 이벤트 처리, 전송과 표시 상태가 얽혀 있다. [썸네일 상태 전환](2026-12-12-thumbnail-state.md) 소유권 결정까지 보류한다. | run, 전송 대기와 ID 해제, browse 통합 시험 |

## 분리한다면 지킬 계약

1. **문자 영역 검출**. [좌표 변환](../../crates/candy-macos/src/vision.rs#L11)과 [Vision 요청](../../crates/candy-macos/src/vision.rs#L40)은 모두 사용된다. 기존 전용 모듈이 없어 같은 디렉터리의 `vision.rs`가 두 함수와 Vision 전용 import를 맡는 방안을 권한다. `lib.rs`는 모듈 선언과 기존 `detect_text`, `vision_rect` 이름의 공개 재노출, 저장도 사용하는 비공개 `rgba_image`를 유지한다. 기존 테스트의 이름과 위치를 유지해 재노출 경로를 검증한다. 작업 스레드의 autoreleasepool, 이미지 수명, 오류와 타이밍 출력, Y축 반전과 패딩을 바꾸지 않는다. [통합 시험](../../crates/candy-macos/tests/formats_and_ocr.rs#L371), [CLI](../../crates/candy/src/cli.rs#L174), [FFI](../../crates/candy-ffi/src/lib.rs#L450), [예제](../../crates/candy-macos/examples/ocr-timing.rs#L26)를 확인한다.
2. **터미널 탐지**. 별도 탐지 파일이 없어 `terminal/probe.rs`로 `TerminalGuard`, `QUERY_ID`, 지원 판정, tmux 조회와 응답 해석, `ensure_passthrough`를 함께 옮기는 방안을 검토한다. 부모의 기존 진입점과 가시성을 유지하고 송신, 이미지 ID, 파일 소비와 셀 크기는 부모에 둔다. [쿼리·버전 시험](../../crates/candy/src/terminal/probe.rs#L204)과 [tmux 판정 시험](../../crates/candy/src/terminal/probe.rs#L230)은 비공개 함수와 함께 옮겨 경로 변화를 대조한다. stdout 판정, 타임아웃, tty 복원 후 신호 차단 해제 순서를 보존한다.

서로 독립적으로 검증한다. 두 경우 모두 새 의존성, 외부 공개 이름, 픽스처와 빌드 설정 변경은 필요하지 않다. 이동 전후 `cargo test --locked --workspace -- --list`에서 시험 이름과 개수를 대조하고 0건이면 중단한다. Rust 포맷·Clippy·전체 시험은 [저장소 지침](../../AGENTS.md#build-and-verification)을 따른다. Vision은 실제 macOS에서 OCR과 FFI를 확인하고, 터미널은 [검증 지침](../../.agents/guides/terminal-and-ui-checks.md)에 따라 실제 터미널과 tmux에서 별도로 확인한다. 이번 조사는 소스와 이력 대조까지 수행했다.

## 2026-12-13 구현 결과

`82585dc`에서 두 후보를 옮겼다. 함수 본문과 주석은 빈 줄을 제외하고 원문과 같다.

- `candy-macos/src/lib.rs` 786줄에서 702줄, 새 `vision.rs` 95줄. `lib.rs`는 `pub use vision::{detect_text, vision_rect}`로 기존 경로를 유지하고 비공개 `rgba_image`를 계속 소유한다. 시험 위치와 이름은 그대로다.
- `candy/src/terminal.rs` 843줄에서 613줄, 새 `terminal/probe.rs` 248줄. `supported`는 `pub use`, `placeholders_supported`와 `ensure_passthrough`는 `pub(crate) use`로 다시 내보내 호출부를 바꾸지 않았다. 탐지 시험 3개의 경로만 `terminal::tests`에서 `terminal::probe::tests`로 바뀌었다.
- `cargo test --locked --workspace -- --list`는 전후 134개이고 위 3개 경로를 맞추면 같다. 포맷·Clippy·Rust 시험 134개, `scripts/build-app.sh --debug` 뒤 Swift 시험 36개가 통과했다. 실제 터미널·tmux 화면과 GUI OCR은 직접 확인하지 않았고 가상 터미널 시험으로 대신했다.
