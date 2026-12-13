# Candy 테스트 공백 감사

2026-12-13, `theand-fork`의 `cbcf900`. 전체 저장소의 테스트 진입점과 픽스처를 조사하고 원본 보존, 앱 종료·저장, 편집 이력, 네이티브 디코드·문자 검출, 터미널 전송 순으로 실제 호출과 단언을 대조했다. 기존 Rust 134건과 Swift 36건이 통과했다. 아래 **5건은 자동 검증 공백**이다. 이 조사에서 해당 제품 동작이 잘못됐다는 증거는 나오지 않았다.

## 우선순위와 최소 회귀 시험

| 동작과 위험 | 기존 시험의 보호 범위 | 확정 공백 | 가장 작은 확인 방법 |
|---|---|---|---|
| 수정한 문서를 저장하고 닫을 때 다른 창을 닫거나 편집이 사라짐 | [세션 시험](../../macos/Tests/CandyKitTests/EngineTests.swift#L89)이 저장 실패 후 편집 상태와 출력·설정을 확인한다. [가져오기 시험](../../macos/Tests/CandyKitTests/CLIImportTests.swift#L103)은 수정하지 않은 문서를 닫는다. | [저장 시트](../../macos/Sources/CandyKit/EditorWindow.swift#L506)에서 [닫기 완료](../../macos/Sources/CandyKit/EditorWindow.swift#L574)까지 수정 문서를 실제로 닫는 경로와 늦게 열린 창을 함께 확인하지 않는다. | 임시 복사본을 수정하고 닫기 확인 중 다른 창을 연다. 저장 취소 시 두 창과 편집 상태가 남고, 다시 저장에 성공하면 처음 창만 닫히고 출력에 편집이 반영되는지 AppKit에서 확인한다. |
| 종료 취소 뒤 편집 잠금이 남거나 대기 파일이 유실됨 | [잠금 시험](../../macos/Tests/CandyKitTests/EngineTests.swift#L373)은 한 창의 플래그를 직접 바꾼다. [메뉴 시험](../../macos/Tests/CandyKitTests/ApplicationTests.swift#L22)은 마지막 창 닫기와 다시 열기를 다룬다. | [종료 처리](../../macos/Sources/CandyKit/Application.swift#L123)가 모든 창을 잠그고 [도착한 URL](../../macos/Sources/CandyKit/Application.swift#L58)을 취소 후 한 번씩 여는 과정이 빠졌다. | 창 두 개 중 하나를 수정하고 종료 확인 중 세 번째 파일 열기를 전달한다. 취소 전 새 창이 없고 취소 후 한 번만 열리며 기존 두 창이 편집 가능한지 격리된 앱에서 확인한다. |
| CLI 강제 저장으로 원본 별칭이 교체됨 | [CLI](../../crates/candy/tests/cli.rs#L212)는 동일 경로의 강제 저장 거부를, [FFI](../../crates/candy-ffi/src/lib.rs#L669)는 이동 전후 원본과 링크 보호를 검증한다. | [별도 출력 분기](../../crates/candy/src/cli.rs#L257)에 원본을 가리키는 다른 이름과 `--force`를 함께 주지 않는다. [원본 편집 시험](../../crates/candy/tests/cli.rs#L106)은 심링크를 따라가는 성공 경로다. | 기존 CLI 시험에 하드 링크와 심링크 두 출력을 넣는다. 거부 상태, 원본 바이트, 같은 파일인지와 심링크 자체의 존속을 확인한다. |
| 로컬 tmux에서 늦게 읽은 썸네일이 새 화면에 표시됨 | [로더](../../crates/candy/src/browse/loader.rs#L245)는 스캔과 크기 변경을 모의 요청으로 검증한다. [가상 터미널](../../crates/candy/tests/browse.rs#L166)은 큰 미리보기 파일 타임아웃을, [격자 시험](../../crates/candy/tests/browse.rs#L315)은 인라인 전송을 검증한다. | [대기 파일 정리](../../crates/candy/src/browse/mod.rs#L166)와 [썸네일 완료](../../crates/candy/src/browse/mod.rs#L311)가 이어지는 구간에서 스캔을 바꾸지 않는다. | 기존 가상 터미널의 로컬 tmux 설정으로 타일 파일을 보류하고 재스캔한다. 이전 ID가 새 프레임에 나오지 않고 새 요청 파일을 소비하면 새 ID가 표시되며 이전 파일이 정리되는지 확인한다. |
| 픽셀 한도를 넘은 사진을 검사할 때 헤더까지 유실됨 | [보고서 시험](../../crates/candy/src/inspect.rs#L249)은 오류 값을 직접 넣는다. [네이티브 시험](../../crates/candy-macos/tests/formats_and_ocr.rs#L340)은 크기를 바꾼 JPEG의 미리보기를 거부한다. | 실제 [inspect](../../crates/candy/src/inspect.rs#L8)가 헤더 성공과 로드 실패를 결합해 정상 종료하는지 두 시험만으로 알 수 없다. | 기존 JPEG 헤더 표본으로 CLI JSON의 성공 종료, 폭·높이, 빈 pixels와 pixels_error의 한도 문구를 함께 단언한다. |

## 실행 근거

- `cargo test --locked --workspace --no-fail-fast` 종료 0. CLI 단위 57, 브라우저 9, 명령 7, 표준 입력 5, 코어 25, 저장 옵션 3, FFI 8, macOS 7, 형식·OCR 13건이다. 문서 시험 0건은 제외했다.
- `cargo build --locked -p candy-ffi` 뒤 `scripts/swift.sh test` 종료 0. Swift Testing 3개 스위트의 36건을 확인했다. 제품 변경이 없어 테스트용 아카이브를 빌드하고 기존 앱 번들은 교체하지 않았다.
- 별도 일회성 확인으로 [합성 카드](../../crates/candy-macos/tests/fixtures/README.md)의 PNG 사본을 임시 디렉터리에 만들었다. 디버그 CLI로 각 링크에 `rotate --cw -o <링크> --force`를 실행했다. 두 번 모두 종료 1, 원본 바이트와 파일 동일성, 링크 종류가 유지됐다. JPEG 사본의 SOF를 10000 x 10000으로 바꾼 뒤 `inspect --json`은 종료 0, JPEG, 폭·높이 각 10000, `pixels: null`, `Image exceeds the 64-megapixel limit`을 반환했다. 두 확인은 현재 동작의 근거이며 저장소에 시험을 추가하지 않았다.

## 이미 보호되는 동작과 한계

[인코더 실패](../../crates/candy-core/tests/save_options.rs#L128)는 기존 출력 바이트와 파일 수를, [편집 이력](../../crates/candy-core/src/history.rs#L138)은 캐시에서 빠진 뒤의 픽셀과 분기 상태를 확인한다. [SVG](../../crates/candy-core/src/svg.rs#L339)는 gzip과 참조 문서의 누적 한도, [문자 검출](../../crates/candy-macos/tests/formats_and_ocr.rs#L371)은 카드의 글자 픽셀과 영역 안팎을 검증한다. [오래된 검출](../../macos/Tests/CandyKitTests/EngineTests.swift#L76)은 직접 결과를 전달해 폐기를 확인하고, [임시 가져오기](../../macos/Tests/CandyKitTests/CLIImportTests.swift#L16)는 권한과 무관한 파일의 보존을 검증한다.

실제 종료·저장 시트, 물리 터미널과 tmux 렌더링, Finder 연결, 다른 macOS 버전의 코덱, 사이트·배포·녹화 스크립트의 동작은 검증하지 않았다. 테스트가 실행됐어도 모든 메뉴와 포맷 조합의 단언을 전수 판정하지 않았다. 의도적인 코드 변형 시험은 하지 않았다.

## 2026-12-13 후속 시험

다섯 공백을 모두 시험으로 옮겼다. 제품 코드는 바꾸지 않았다.

| 공백 | 시험 | 검출 확인(일시 변형) |
|---|---|---|
| 수정 문서 저장 후 닫기 | [WindowFlowTests](../../macos/Tests/CandyKitTests/WindowFlowTests.swift) `savingOnCloseClosesOnlyThatWindowAfterALateOpen`, `9b2aa6a` | 닫기 완료가 다른 창을 닫게 함, 확인 시트의 Cancel을 승인으로 처리 |
| 종료 취소 | 같은 파일 `cancelingQuitUnlocksEditorsAndOpensTheQueuedFileOnce`, `9b2aa6a` | 잠금 해제 생략, 대기 파일 두 번 열기, 종료 중 열기 요청을 대기열에 넣지 않음 |
| 강제 저장의 원본 별칭 | [cli.rs](../../crates/candy/tests/cli.rs) `force_never_replaces_the_original_through_a_hard_link`, `..._symlink`, `d819b02` | `protect_original` 호출 제거 |
| 늦은 썸네일 | [browse.rs](../../crates/candy/tests/browse.rs) `a_rescan_discards_a_thumbnail_file_the_terminal_has_not_read`, `2ae1116` | 대기 파일 정리에서 썸네일 조건을 항상 참으로 |
| 픽셀 한도 초과 검사 | cli.rs `inspect_reports_headers_of_an_image_over_the_pixel_limit`, `d819b02` | 픽셀 로드 오류를 그대로 반환 |

- 저장 확인은 확인 시트의 Cancel과 Save로 구동한다. 첫 사본은 `session.save`로 저장했다. 이 프로세스의 `NSSavePanel`은 원격 패널이라 확인하면 런 루프가 멈춰 저장 패널의 확인·취소는 시험하지 않았다. 필요하면 저장 URL 선택을 주입하는 이음새가 있어야 한다.
- 늦은 썸네일 시험은 이미지 한 장짜리 임시 폴더와 가짜 tmux를 쓰고 sleep 없이 출력 이벤트로 진행한다. 30회 반복과 전체 병렬 실행에서 통과했다.
- `cargo test --locked --workspace` 138건, `scripts/build-app.sh --debug` 뒤 `scripts/swift.sh test` 38건(4개 스위트)이 통과했다. Swift 시험은 실행 중 실제 창과 시트를 잠깐 띄운다.
