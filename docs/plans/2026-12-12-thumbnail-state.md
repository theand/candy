# ARCH-003 썸네일 상태 전환 일원화

> 작성 2026-12-12 23:53 KST · Codex (GPT-6) · `theand-fork`
>
> 기준 `fce8a26216971ae5434dfc3367481e47d475fb6e` · `/Users/ciao/Works/MyOwn/macapp/candy`

[작업 목록](../TODO.md#arch-003) · [구조 점검](../reviews/architecture-review-2026-12-12.md)

**쉽게 말하면** 터미널에 이미지를 바로 보낼 때와 tmux가 임시 파일을 읽었을 때 이벤트 루프가 각각 썸네일의 상태를 기록한다. 같은 결과를 반영하는 규칙을 한곳에 모으되 실제 전송이 끝나는 시점은 구별한다.

## 재개 조건과 첫 확인

사용자가 이 후보를 선택한 뒤 시작한다. 루트와 브랜치, `git merge-base --is-ancestor fce8a26 HEAD`, `git status --short --untracked-files=all`을 확인한다. 기준이 달라졌으면 아래 근거를 다시 대조하고 겹치는 로컬 변경은 보존한다. 설계나 구현 전에 `$grilling`으로 다음 질문을 하나씩 결정한다.

1. 전송이 끝난 결과의 유효성을 어느 모듈까지 책임지게 할까?
2. 전송 대기 중 격자를 떠난 경우와 디코딩 도중 떠난 경우를 어떤 관찰로 구별할까?
3. 화면 테스트는 어느 시점까지 실제 전환을 거쳐야 할까?

## 읽을 순서와 근거

1. [작업 지침](../../AGENTS.md), [터미널 검증 지침](../../.agents/guides/terminal-and-ui-checks.md), [탐색 동작](../../README.md#browse-a-directory)을 읽는다. 현재 별도 ADR이 없다.
2. [격자의 보존과 누락 판정](../../crates/candy/src/browse/grid.rs#L127), [요청 확인](../../crates/candy/src/browse/loader.rs#L90), [결과 처리 순서](../../crates/candy/src/browse/mod.rs#L568)를 따라간다. 먼저 같은 파일을 다시 스캔할 때 어떤 요청을 폐기하는지 표시한다.
3. [전송 방식](../../crates/candy/src/terminal.rs#L270)과 [즉시 완료 및 파일 완료](../../crates/candy/src/browse/mod.rs#L257)를 대조한다. 파일을 기다릴 때는 [그리기 전 검사](../../crates/candy/src/browse/mod.rs#L166)도 영향을 준다. [화면 테스트](../../crates/candy/src/browse/view.rs#L788)는 결과를 직접 넣는다.

검색 범위는 숨김 가이드, TODO, 기존 계획 두 건, 리뷰, 보관 문서와 전체 로컬 ref의 문서 이력이다. `Thumbnail`, `PendingFile`, 썸네일, `browse/mod.rs`, `browse/grid.rs`, `browse/loader.rs`를 대조했다. `77af511`의 요청 중복 방지, `d64df72`의 로딩 안내와 `4354977`의 ID 확보는 완료됐다. 즉시 전송과 파일 완료가 상태 표를 직접 바꾸는 두 곳을 정리하는 작업은 찾지 못해 신규 등록했다.

## 완료 조건

- 이벤트 루프에서 상태 표의 내부 표현을 조합해 두 번 쓰지 않아도 즉시 성공, 빈 폴더, 실패, 파일 대기와 완료가 구분된다. 오래된 스캔, 경로, 타일 크기의 결과가 새 선택을 덮지 않는다.
- 격자를 떠나면 새로 도착한 디코드 결과는 버린다. 이미 전송 중이며 보존 범위 안인 요청은 유지할 수 있다. 처음 로딩을 시작한 시각과 150ms 안내, 파일 소비 대기 500ms와 한 번의 재전송을 유지한다.
- 미리보기 우선순위, 결과를 수신한 뒤의 요청 확인, 메인 스레드 터미널 쓰기, 화면 교체 후 ID 해제를 보존한다. 새 스레드나 저장소, ID 상한 변경, 탐색 동작 변경은 범위 밖이다.
- 기준에서 `cargo test --locked -p candy --bin candy browse::` 28건과 `cargo test --locked -p candy --test browse` 9건이 통과했다. 필터가 0건이면 실패로 보고 테스트 이름을 재확인한다. [기존 통합 시험](../../crates/candy/tests/browse.rs#L166)의 파일 유실과 [격자 시험](../../crates/candy/tests/browse.rs#L315)을 함께 확인한다. 실제 tmux에서 격자를 벗어나고 돌아오는 화면은 별도로 검증한다.
- 전체 검증은 `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` 순서로 한다.
