# Candy 의존성 점검 (2026-12-11)

Rust 1.100.0에서 crates.io의 직접 의존성 18개를 확인했다. 16개는 이미 최신 안정 버전이었다. `serde_json`은 기존 제약 안에서 갱신했고, `resvg`는 제약을 넓히고 새 API에 맞췄다. Rust 1.100.0과 macOS 14 하한은 그대로 유지했다.

| 직접 의존성 | 이전 잠금 | 기존 제약 내 최신 | 최신 안정 | 적용 |
|---|---|---|---|---|
| `serde_json` | 1.0.154 | 1.0.157 | 1.0.157 | 1.0.157 |
| `resvg` | 0.50.0 | 0.50.0 | 0.51.0 | 0.51.0 |

- `a4c2b5c`는 `serde_json`과 간접 의존성 12개를 갱신했다. `fontconfig-parser`가 기존 `roxmltree` 0.21을 공유하게 되어 0.20이 잠금 파일에서 빠졌다.
- `c8cf32d`는 [resvg 0.51](https://github.com/linebender/resvg/blob/v0.51.0/CHANGELOG.md)의 새 리소스 API를 사용한다. 중첩 SVG의 공유 용량 제한, 비트맵 제외, 텍스트를 만났을 때만 시스템 글꼴을 읽는 동작을 유지했다. 새 필터 의존성에도 기존 SVG 전용 크기 최적화 설정을 적용했다.
- `ab416d6`에서 [dtolnay/rust-toolchain](https://github.com/dtolnay/rust-toolchain/compare/683b588c487a69d01f6c6ddf40f036ff682cc2c8...d915a31d3cb64096b97269d1c7dd6373c82e7d31) 고정 SHA를 공식 `v1` 커밋으로 갱신했다. 두 커밋의 `action.yml`은 동일했고, 프로젝트 CI YAML은 SHA만 바뀌었다. 다른 Actions 6개는 현 메이저 태그가 최신 안정 릴리스 커밋과 일치했다.
- SwiftPM에는 외부 패키지나 `Package.resolved`가 없었다. 온라인 `cargo update --dry-run --verbose`에서 추가 갱신은 0건이었다.

## 검증

- Apple Silicon, macOS 27.2.1, Xcode 27.2에서 Cargo fmt, Clippy 전체 타깃과 Rust 워크스페이스 테스트 132개가 통과했다.
- 디버그와 릴리스 앱 빌드, Swift Testing 34개, 릴리스 번들의 엄격한 서명 검증을 통과했다. 번들에 포함된 CLI는 `candy 0.4.0`을 보고했다.
- 같은 호스트에서 새 SVG 렌더러 적용 전후로 저장소 입력 3개를 CLI에서 90도 회전하고 PNG로 내보냈다. 크기는 모두 그대로였다. 웹 로고는 1,048,576픽셀 전부 일치했다. 앱 아이콘은 1,048,576픽셀 중 33,046개가 달랐고 최대 채널 차이는 2/255였다. 한영 텍스트 샘플은 950,400픽셀 중 34개가 달랐고 최대 채널 차이는 8/255였다. 전후 이미지를 나란히 봤을 때 글자 누락이나 배치 변화는 보이지 않았다.
- 원격 GitHub Actions, macOS 14 실기, 설치 및 앱 화면 검증은 실행하지 않았다.
