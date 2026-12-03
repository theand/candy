# ARCH-002 내보내기 형식 판정과 품질 규칙 집중

> 작성: 2026-11-23 01:30 KST · Codex (GPT-6)
>
> 기준: `theand-fork` · `f814c9ca587370cd60749e9426cd02b2ecce3745` · `/Users/ciao/Works/MyOwn/macapp/candy`

[TODO](../TODO.md#arch-002) · [구조 점검](../reviews/architecture-review-2026-11-23.md#arch-002-내보내기-형식-판정과-품질-규칙-집중)

**쉽게 말하면** CLI와 GUI에서 실제로 저장할 형식과 품질을 여러 번 판단합니다. Rust 인코더가 쓰는 규칙의 소유자를 먼저 좁힙니다. 조기 오류와 원본 보호, GUI의 표시와 설정 기억은 지금과 같아야 합니다.

## 시작 전 확인

저장소 루트와 `theand-fork`를 확인하고 리베이스 후 기준 커밋이 현재 브랜치에 포함되는지 `git merge-base --is-ancestor 9af54b4 HEAD`로 확인합니다. 이 커밋은 작성 당시의 `f814c9c`와 패치 ID가 같습니다. `git status --short --untracked-files=all`로 기존 작업을 식별하고 겹치는 파일은 보존합니다. [AGENTS.md](../../AGENTS.md)의 C 소유권 및 저장 계약과 [README 형식 안내](../../README.md#formats-and-current-limits)를 먼저 읽습니다.

## 현재 구현과 이력

- [candy-core](../../crates/candy-core/src/lib.rs#L501)의 내장 인코더 선택과 `SaveOptions`가 확장자·품질을 해석합니다. [candy-macos](../../crates/candy-macos/src/lib.rs#L135)는 Image I/O 확장자를 따로 해석하고 [내보내기](../../crates/candy-macos/src/lib.rs#L501)에서 두 인코더 경로를 고릅니다.
- [CLI](../../crates/candy/src/cli.rs#L276)는 로드 전 옵션을 검사합니다. [C 어댑터](../../crates/candy-ffi/src/lib.rs#L341)는 C 값과 원본 보호를 검증하고 저장 성공 후에만 저장 상태를 갱신합니다. [Swift 저장 화면](../../macos/Sources/CandyKit/SaveFormatView.swift#L7)의 UI 모델은 확장자 별칭과 품질 규칙을 알고 있습니다.
- 기준에서 Rust 전체 72건 및 Swift 전체 24건이 통과했습니다. 주요 계약은 [Rust 저장 옵션](../../crates/candy-core/tests/save_options.rs), [Image I/O 재열기](../../crates/candy-macos/tests/formats_and_ocr.rs#L85), [CLI 출력 보존](../../crates/candy/tests/cli.rs#L141), [Swift 설정](../../macos/Tests/CandyKitTests/SaveOptionsTests.swift)과 [문서별 설정](../../macos/Tests/CandyKitTests/EngineTests.swift#L99)에서 검증합니다.

활성 계획, 보관 문서, 숨김 가이드, 전체 로컬 ref의 문서 이력에서 `ExportFormat`, `SaveOptions`, `SaveFormatView.swift`, `candy-macos/src/lib.rs`를 대조했습니다. 포맷 확대 `34eb25f`, 품질 옵션 `3881e6f`, Image I/O 최고 품질 보정 `f64a5dc`는 완료됐습니다. 공통 형식 판정의 소유권을 집중하는 별도 작업은 기존 기록에서 찾지 못했습니다.

## 보존할 동작과 완료 조건

- Rust에서 같은 확장자 별칭 및 기본 품질을 여러 모듈이 다시 정의할 필요를 줄입니다. 현재 CLI의 옵션 오류 시점과 문구, C 입력값 검증, Rust 호출자의 검증을 보존합니다.
- JPEG 92, WebP 무손실 기본과 손실 품질 80, HEIC·AVIF·JPEG 2000 품질 85를 보존합니다. HEIC·AVIF의 품질 100 보정, OS별 AVIF 가용성, BMP의 Image I/O 경로, 기존 별칭과 확장자를 유지합니다.
- 원본 별칭 보호와 별도 출력의 덮어쓰기 규칙, 원자적 저장, CLI의 명시적 `--in-place`, Swift 저장 화면의 포맷 순서·품질 표시·문서별 설정 확정 시점을 보존합니다.
- 기존 타입과 인터페이스를 우선 검토합니다. Swift까지 규칙을 공유할지 결정할 때 현재 C 어댑터에 생기는 변경 비용과 테스트 효과를 확인합니다. 새 포맷, CLI 문법, 코덱 변경과 저장 UI 재설계는 범위 밖입니다.
- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `scripts/build-app.sh --debug`, `scripts/swift.sh test`를 실행합니다. 집중 필터는 0건을 통과로 세지 않습니다. CLI의 실패 시 기존 파일 보존, FFI의 저장 실패 상태, Swift 설정, Native Image I/O 인코딩 결과를 확인합니다.

## 재개 방법

사용자가 이 후보를 선택한 뒤 `$grilling`으로 Rust의 형식 판정 소유권, 검증 순서, Swift와 공유할 범위를 정합니다. 첫 행동은 별칭과 품질 규칙을 호출부별로 대조하고 내장 인코더와 Image I/O 사이에서 공유할 최소 범위를 확인하는 것입니다.
