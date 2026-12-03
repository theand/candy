# ARCH-001 열기 형식 목록 일원화

> 작성: 2026-11-23 01:30 KST · Codex (GPT-6)
>
> 기준: `theand-fork` · `f814c9ca587370cd60749e9426cd02b2ecce3745` · `/Users/ciao/Works/MyOwn/macapp/candy`

[TODO](../TODO.md#arch-001) · [구조 점검](../reviews/architecture-review-2026-11-23.md#arch-001-열기-형식-목록-일원화)

**쉽게 말하면** Finder와 Candy의 열기 패널이 같은 이미지 형식 목록을 따로 관리합니다. 한 선언에서 목록을 공급하고 Finder의 문서 연결과 macOS 버전별 필터를 그대로 유지합니다.

## 시작 전 확인

저장소 루트와 `theand-fork`를 확인하고 리베이스 후 기준 커밋이 현재 브랜치에 포함되는지 `git merge-base --is-ancestor 9af54b4 HEAD`로 확인합니다. 이 커밋은 작성 당시의 `f814c9c`와 패치 ID가 같습니다. `git status --short --untracked-files=all`로 기존 작업을 식별하고, 겹치는 변경이 있으면 작성자 작업을 보존합니다. [AGENTS.md](../../AGENTS.md)의 네이티브 검증 규칙과 [README 개발 절차](../../README.md#development)를 먼저 읽습니다.

## 현재 구현과 이력

- [Application.swift](../../macos/Sources/CandyKit/Application.swift#L87)의 열기 패널은 Swift 목록을 `UTType`으로 변환합니다. OS가 해석할 수 없는 항목은 빠집니다.
- [build-app.sh](../../scripts/build-app.sh#L70)는 같은 목록을 `CFBundleDocumentTypes`의 `LSItemContentTypes`에 별도로 적습니다. 디버그 번들을 파싱한 결과 21개 값과 순서가 같았습니다. [macOS 로드](../../crates/candy-macos/src/lib.rs)와 실제 열기 가능 여부는 별도 확인이 필요합니다.
- [ApplicationTests.swift](../../macos/Tests/CandyKitTests/ApplicationTests.swift#L22)는 메뉴와 창 재개를 검증합니다. 형식 목록을 검증하는 단언은 현재 없고, Swift 전체 24건은 구조 점검 기준에서 통과했습니다.

활성 계획, 보관 문서, 숨김 가이드, 전체 로컬 ref의 문서 이력에서 `Application.swift`, `build-app.sh`, `openableTypes`, `LSItemContentTypes`를 대조했습니다. 네이티브 전환 `d234a10`, 포맷 확대 `fa6f5f1`, SVG 등록 `9be8ccd`는 완료됐습니다. 두 소비자의 선언을 일원화하는 작업은 별도 기록이 없어 새 항목으로 등록했습니다.

## 보존할 동작과 완료 조건

- 읽어들이는 21개 식별자와 번들 내 순서, 문서 유형 `Editor`, 핸들러 우선순위 `Alternate`, 포크 앱 이름과 번들 ID를 보존합니다.
- 앱 열기 패널은 현재처럼 파일 다중 선택을 지원하며 해당 macOS가 인식하는 유형 목록을 사용합니다. 구형 macOS에서의 JPEG XL 필터가 대표 검증 대상입니다.
- 하나의 선언을 바꾸면 번들과 열기 패널을 함께 확인할 수 있어야 합니다. 앱 번들과 SwiftPM 테스트에서 목록을 공급할 방법을 먼저 결정합니다. 번들 없이 실행하는 개발 경로의 지원 범위도 이때 정합니다.
- `scripts/build-app.sh --debug`와 `scripts/swift.sh test`를 실행하고, 집중 필터를 사용하면 실제 실행 건수가 0보다 큰지 확인합니다. 생성한 Info.plist를 비교하고 빌드한 앱의 열기 패널과 Finder의 문서 연결을 확인합니다. macOS 14의 검증 결과는 해당 OS에서 실행한 경우에 기록합니다.

디코더, 저장 포맷, 새 형식 지원과 앱 설치는 범위 밖입니다.

## 재개 방법

사용자가 이 후보를 선택한 뒤 `$grilling`으로 단일 소유 위치, SwiftPM 번들 없는 경로, 번들·패널 비교 테스트의 진입점을 확정합니다. 첫 행동은 현재 디버그 번들의 문서 등록과 열기 패널의 소비 경로를 다시 대조하는 것입니다.
