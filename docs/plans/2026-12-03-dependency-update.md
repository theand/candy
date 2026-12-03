# Candy 의존성 점검 (2026-12-03)

Rust 1.100.0에서 직접 의존성 18개의 잠금 버전은 crates.io의 최신 안정 버전과 일치했다. Cargo는 기존 매니페스트 제약에서 간접 의존성 11개를 갱신했다.

| 의존성 | 이전 | 적용 |
|---|---|---|
| image-webp | 0.2.4 | 0.2.5 |
| zune-core | 0.5.3 | 0.5.4 |
| arrayvec | 0.7.8 | 0.7.9 |
| allocator-api2 | 0.2.21 | 0.2.22 |
| litrs | 1.0.1 | 1.1.0 |
| anstream | 1.0.0 | 1.0.1 |
| anstyle | 1.0.14 | 1.0.15 |
| anstyle-parse | 1.0.0 | 1.0.1 |
| anstyle-query | 1.1.5 | 1.1.6 |
| anstyle-wincon | 3.0.11 | 3.0.12 |
| colorchoice | 1.0.5 | 1.0.6 |

`anstyle-query`와 `anstyle-wincon`의 Windows 의존성으로 `windows-sys`와 `windows-link` 0.101.0이 잠금 파일에 추가됐다. 갱신 후 온라인 `cargo update --dry-run`에서 추가 변경은 0건이었다.

SwiftPM은 로컬 타깃과 시스템 프레임워크를 사용한다. CI와 웹사이트 배포에 쓰는 GitHub Actions 6개의 메이저 태그는 각각 최신 릴리스와 같은 커밋을 가리켰고, `dtolnay/rust-toolchain`의 고정 SHA도 공식 `v1` 태그와 일치했다.

## 로컬 검증

- Cargo fmt와 Clippy 전체 타깃 검사(`-D warnings`)를 통과했다.
- Rust 워크스페이스 테스트 120개를 통과했다. WebP 무손실 및 손실 저장, 알파 보존, JPEG 품질, CLI 원본 보호와 macOS 내보내기 형식 재열기를 확인했다.
- 디버그 앱을 빌드하고 Swift Testing 테스트 34개를 통과했다.
- 릴리스 앱 빌드와 번들의 엄격한 서명 검증을 통과했다. 번들에 포함된 CLI가 보고한 버전은 `candy 0.4.0`이었다.
