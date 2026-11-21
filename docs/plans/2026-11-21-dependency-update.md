# Candy 의존성 갱신 (2026-11-21)

## 적용 결과

| 직접 의존성 | 기존 lock | 기존 제약 안 최신 | 최신 안정 | 적용 버전 |
|---|---|---|---|---|
| `base64` | 0.22.1 | 0.22.1 | 0.23.1 | 0.23.1 |
| `resvg` | 0.48.1 | 0.48.1 | 0.50.0 | 0.50.0 |
| `clap` | 4.6.7 | 4.6.9 | 4.6.9 | 4.6.9 |
| `flate2` (테스트) | 1.1.10 | 1.1.11 | 1.1.11 | 1.1.11 |
| `libc` | 0.2.190 | 0.2.191 | 0.2.191 | 0.2.191 |
| `serde_json` | 1.0.152 | 1.0.154 | 1.0.154 | 1.0.154 |

`base64`는 CLI와 `usvg`가 같은 버전을 사용한다. `resvg`는 파싱과 렌더링 수정이 포함된
0.50.0을 적용했다. 기존 SVGZ·시스템 폰트 기능과 내장 비트맵 제외 설정을 검증했다.
두 manifest와 resolver가 생성한 `Cargo.lock`을 갱신했다. 제품 소스 수정 없이 Rust
1.100.0에서 빌드했다. [base64 API](https://docs.rs/base64/0.23.1/base64/),
[resvg 0.50.0 변경 내역](https://raw.githubusercontent.com/linebender/resvg/v0.50.0/CHANGELOG.md)

나머지 직접 의존성은 레지스트리의 최신 안정 버전이었다. SwiftPM에는 외부 의존성이
없다. GitHub Actions의 메이저 태그는 각각 최신 안정 릴리스의 커밋을 가리켰고,
`dtolnay/rust-toolchain`의 SHA는 공식 `v1` 참조와 일치했다. 갱신 후 `cargo update
--offline --dry-run --verbose`에서 추가로 변경할 패키지는 0개였다.

## 검증

- Cargo fmt, Clippy 전체 타깃(`-D warnings`), Rust workspace 테스트 72개 통과.
- 디버그·릴리스 앱 빌드, Swift 테스트 24개 통과.
- 실제 Candy 아이콘 SVG를 CLI로 256×256 PNG로 저장했다. 결과의 투명·불투명 픽셀과 원본 바이트 보존을 확인했다.
- 릴리스 GUI와 CLI는 arm64, 최소 macOS 14.0이었다. 번들의 서명, 메뉴바 설정과 CLI 버전도 확인했다.
- 검증 환경은 Apple Silicon, macOS 26.6.2, Xcode 27.2였다. 원격 CI와 수동 GUI 검증은 이번 범위에서 실행하지 않았다.
