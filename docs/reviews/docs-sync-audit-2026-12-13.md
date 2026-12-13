**Docs Sync Audit: Candy 전체 저장소**

제품 코드와 기존 문서는 변경하지 않았다. `theand-fork`의 `64ef72c` 기준으로 Markdown 41개, 텍스트 2개, HTML 15개를 목록화했다. 설치, CLI, 이미지 검사, 빌드 설정과 배포 절차를 우선 대조했다. 확인한 범위에서 배포나 사용을 막는 P0, P1 어긋남은 없었다.

1. **P2: 이미지 헤더를 읽지 못하면 `inspect --json`이 JSON을 출력하지 않는다.**

   **Drift** [검사 설명](../../README.md#L318)은 디코딩 실패 시 `pixels_error`가 반환된다고 설명한다. 실제로는 먼저 파일 정보와 이미지 헤더를 읽어야 한다. 그 뒤 픽셀만 가져오지 못한 경우에 이 설명이 적용된다.

   **Impact** 여러 파일을 순회하면서 모든 결과를 JSON으로 파싱하는 스크립트는 지원하지 않는 형식에서 빈 출력을 만나 중단될 수 있다.

   **Evidence** `README.md:319`의 설명과 [헤더 읽기](../../crates/candy/src/inspect.rs#L12), [픽셀 읽기](../../crates/candy/src/inspect.rs#L15), [JSON 출력](../../crates/candy/src/inspect.rs#L25)을 대조했다. 형식 인식 실패는 아래에서 직접 확인했다. 헤더가 유효하지만 픽셀 한도를 초과한 JPEG가 정상 종료한 결과는 [테스트 감사](test-gap-audit-2026-12-13.md#L19)에 있다.

   **Suggested update** 파일이나 헤더를 읽지 못하면 오류로 종료한다고 명시한다. 스크립트는 종료 상태를 먼저 확인하고 성공했을 때만 JSON에서 `pixels_error`를 확인하도록 안내한다.

2. **P2: tmux 자동 감지에는 현재 출력 터미널과 창 분할 영역의 일치도 필요하다.**

   **Drift** [단일 이미지 설명](../../README.md#L119)은 전달 설정과 클라이언트 종류를 조건으로 든다. 실제 판정에는 tmux가 알려 준 `pane_tty`와 표준 출력의 tty가 같아야 한다. [폴더 탐색](../../README.md#L197)도 이 조건을 쓴다.

   **Impact** 다른 터미널에서 이전 세션의 `TMUX`를 물려받으면 Ghostty나 kitty에서도 단일 이미지는 편집기로 열리고 탐색기는 지원하지 않는 터미널로 판정할 수 있다. 전달 설정을 다시 켜는 것만으로는 해결되지 않는다.

   **Evidence** `README.md:120`, `crates/candy/src/cli.rs:236`, `crates/candy/src/browse/mod.rs:501`, `crates/candy/src/terminal/probe.rs:52`와 [일치 조건](../../crates/candy/src/terminal/probe.rs#L70)을 비교했다. [다른 tty를 거부하는 단언](../../crates/candy/src/terminal/probe.rs#L245)과 [검증 가이드의 상속 사례](../../.agents/guides/terminal-and-ui-checks.md#L14)도 확인했다.

   **Suggested update** 자동 감지 조건에 출력 tty 일치를 추가하고 예상 밖의 동작이 생기면 현재 터미널이 가리키는 tmux 세션을 확인하도록 안내한다.

3. **P3: 공개 릴리스 예시에서 포크와 upstream의 대상 브랜치를 구분할 여지가 있다.**

   **Drift** 적용 대상이 모호하다는 추정이다. [공개 명령](../releasing.md#L126)은 `main`과 태그를 전송하고 [첨부 파일](../releasing.md#L129)은 포크 ZIP을 사용한다. [뒤의 설명](../releasing.md#L133)은 Homebrew와 웹사이트 작업부터 upstream 절차로 구분한다.

   **Impact** 포크를 작업한 브랜치와 다른 브랜치를 게시 대상으로 고를 수 있다. 태그가 따로 전송되므로 릴리스가 반드시 실패한다고 단정할 수 없다. 개인 DMG 절차에는 영향이 없다.

   **Evidence** [포크 작업 브랜치](../../AGENTS.md#L42)와 [포크 ZIP 이름](../../scripts/release.sh#L37)을 확인했다. 로컬 `main`의 `ef7e868:scripts/release.sh:37`은 `Candy-$version-macos-arm64.zip`을 쓴다. 웹사이트가 참조하는 upstream 주소는 [배포 가이드](../releasing.md#L145)와 일치한다.

   **Suggested update** 예시 앞에 어느 저장소와 브랜치에서 실행하는지 명시한다. 포크용 예시라면 검증한 커밋, 게시할 브랜치와 태그, 첨부할 ZIP을 함께 확인하도록 적는다.

**Likely Docs To Update**

- [README.md](../../README.md)의 Terminal workflow와 이미지 검사 설명에 각각 자동 감지 조건과 JSON을 받을 수 있는 조건을 명시한다.
- [docs/releasing.md](../releasing.md)의 Publish 예시는 공개 릴리스 대상을 정할 때 함께 검토한다. 로컬 DMG 명령은 그대로 둔다.

**Surveyed But Not Deeply Inspected**

- `docs/releases/`, `docs/archive/`, 기존 계획과 보고서는 당시 버전별로 재현하지 않았다. 과거 릴리스 문구 검증은 그 태그의 코드와 대조해야 한다.
- `PRODUCT.md`, `DESIGN.md`와 웹사이트 가이드는 범위, 설치 경로와 배포 방식을 확인했다. 언어별 화면 문구, 단축키 전체, 데모 장면과 소셜 카드의 시각적 일치 여부는 후속 화면 점검 대상이다.
- C 헤더는 Rust 함수 이름 집합을 대조했다. 타입, 포인터 수명과 Swift 호출부 전체는 별도 API 검토가 필요하다.

**Checks Run**

- `git ls-files '*.md' '*.txt' '*.html' | awk -F. '{print $NF}' | sort | uniq -c` 결과는 HTML 15개, Markdown 41개, 텍스트 2개다. `git ls-files '*.html' | cut -d/ -f1 | sort | uniq -c` 결과는 docs 2개, scripts 10개, site 3개다. 이 보고서 추가 전 집계다.
- `python3 -B ~/.agents/skills/docs-sync-audit/scripts/docs_drift.py --top 30`은 문서 43개에서 후보 14건을 표시했다. `Env names in code: 0   documented: 10`은 실제 사용 여부와 다르다. 아래와 같이 모두 재확인했다.
  - `docs/releasing.md:13`, `docs/releasing.md:21`은 검사기가 경로 맨 앞의 점을 누락했다. `readlink .agents/skills/ciao-package-macos-dmg`과 `ls -l .agents/skills/ciao-package-macos-dmg/scripts/{package_dmg,install_from_dmg}.sh`로 이 Mac의 공유 스킬과 실행 파일을 확인했다. `docs/reviews/performance-audit-2026-12-13.md:74`와 `:75`는 [앞서 이동한 작업 폴더](performance-audit-2026-12-13.md#L70)에서 `ls -l`로 `measure_resize.py`의 존재를 확인했다. 임시 폴더를 지우면 이 재실행 절차는 쓸 수 없다.
  - `rg -n 'CANDY_TEST_APPEARANCE|CANDY_APP|SSH_CLIENT|SSH_CONNECTION|SSH_TTY|const QUERY_ID|CARGO_TARGET_DIR|SIGNING_IDENTITY|CANDY_SWIFT_BUILD_SYSTEM|CANDY_PREVIEW_URL' macos/Sources/Candy/main.swift crates/candy/src/{launcher,terminal,terminal/probe}.rs scripts/{swift,build-app,release,build-og}.sh`로 대조했다. `macos/Sources/Candy/main.swift:9`, `crates/candy/src/launcher.rs:131`, `crates/candy/src/terminal.rs:126`, `scripts/swift.sh:9`, `scripts/swift.sh:21`, `scripts/release.sh:20`, `scripts/build-og.sh:21`에서 참조한다. `crates/candy/src/terminal/probe.rs:11`의 `QUERY_ID`는 Rust 상수다.
- `target/debug/candy --help`와 `for command_name in browse edit inspect resize rotate crop mosaic flatten; do target/debug/candy "$command_name" --help | rg '^Usage:'; done`으로 명령과 인자 형태를 확인했다. PNG 파일과 같은 데이터를 표준 입력으로 보낸 경우 모두 표준 출력 리디렉션을 거부했다. 이는 `README.md:122`의 설명과 일치한다.
- 아래 명령으로 검사 명령의 종료 코드, JSON의 픽셀 오류와 표준 오류를 확인했다. PNG는 `0 None`, 형식 미인식 입력은 `1 empty candy: Unknown image format`이었다. 여기서 `None`은 JSON의 null, `empty`는 빈 표준 출력이다.

```sh
python3 -B - <<'PY'
import json, subprocess
for path in ['crates/candy-macos/tests/fixtures/sample.png', 'README.md']:
    r = subprocess.run(['target/debug/candy', 'inspect', '--json', path], capture_output=True)
    print(path, r.returncode, json.loads(r.stdout)['pixels_error'] if r.stdout else 'empty', r.stderr.decode().strip())
PY
```

- `rg -n 'pane_tty == tty|ttys009|stdout_tty\(\)|placeholders_supported\(|terminal::supported\(' crates/candy/src/{terminal.rs,browse/mod.rs,cli.rs}`에서 자동 감지의 호출부와 다른 tty를 거부하는 조건을 확인했다.
- `git rev-list --left-right --count ef7e868...64ef72c`은 로컬 main 쪽 고유 커밋 0개, 포크 쪽 127개였다. `git show ef7e868:scripts/release.sh | rg -n 'archive='`와 `rg -n 'archive=' scripts/release.sh`의 ZIP 이름이 다르다. `rg -c 'v0\.4\.0/Candy-0\.4\.0-macos-arm64\.zip' site -g '*.html'` 결과는 각 언어 페이지에서 3줄씩이다.
- `rust-toolchain.toml`, `Cargo.toml`, `macos/Package.swift`, `.github/workflows/ci.yml`과 앱 조립, Swift 빌드, 서명 스크립트에서 빌드 조건, 앱 식별자, 도구 경로와 출력 이름을 대조했다.
- 아래 명령으로 C 헤더와 Rust 구현을 대조한 결과는 `22 22 []`로 이름 집합이 일치했다.

```sh
python3 -B - <<'PY'
import re
from pathlib import Path
h = set(re.findall(r'\b(candy_\w+)\s*\(', Path('macos/Sources/CCandy/include/candy.h').read_text()))
r = set(re.findall(r'fn (candy_\w+)\s*\(', Path('crates/candy-ffi/src/lib.rs').read_text()))
print(len(h), len(r), sorted(h ^ r))
PY
```

**Not Tested**

- 설치, 앱 실행, 실제 tmux 화면, 인증서 서명, 공증, 게시, 원격 링크 응답은 검증하지 않았다. 로컬 브랜치 비교로 원격 상태를 판단하지 않았다.
- 웹사이트가 사용하는 데모와 소셜 카드는 재생성하지 않았다. `scripts/og/index.html`과 `scripts/build-og.sh`에서 생성하는 이미지가 최신 화면과 일치하는지는 확인하지 않았다.

**Assumptions**

- 이 포크의 로컬 설치와 upstream 배포는 [README의 구분](../../README.md#L24)을 따른다. 공유 스킬이 연결된 현재 Mac을 로컬 설치의 기준으로 삼았다. 도구가 제시한 후보의 등급은 수동 확인 후 판단했다.
