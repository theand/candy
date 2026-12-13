use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};
fn source() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../candy-macos/tests/fixtures/sample.png")
}
fn run(args: &[&str], input: &Path, output: &Path) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_candy"));
    cmd.arg(args[0])
        .arg(input)
        .arg("-o")
        .arg(output)
        .args(&args[1..]);
    cmd.output().unwrap()
}
#[test]
fn commands_produce_expected_images_and_protect_originals() {
    let temp = tempfile::tempdir().unwrap();
    let src = temp.path().join("한글 original.png");
    std::fs::copy(source(), &src).unwrap();
    let original = std::fs::read(&src).unwrap();
    let cases = [
        (vec!["resize", "--width", "500"], (500, 330)),
        (vec!["rotate", "--cw"], (660, 1000)),
        (vec!["rotate", "--ccw"], (660, 1000)),
        (vec!["crop", "--rect", "40,50,200,100"], (200, 100)),
        (vec!["mosaic", "--rect", "40,50,200,100"], (1000, 660)),
        (vec!["flatten", "--background", "#223344"], (1000, 660)),
    ];
    for (i, (args, dimensions)) in cases.iter().enumerate() {
        let output = temp.path().join(format!("result-{i}.png"));
        let result = run(args, &src, &output);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let image = candy_macos::load(&output).unwrap();
        assert_eq!(image.dimensions(), *dimensions);
        let first = std::fs::read(&output).unwrap();
        assert!(!run(args, &src, &output).status.success());
        assert_eq!(std::fs::read(&output).unwrap(), first);
        assert!(!run(args, &src, &src).status.success());
        assert_eq!(std::fs::read(&src).unwrap(), original);
    }
}
#[test]
fn control_characters_in_paths_stay_in_files_and_json_but_not_terminal_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("album\nphoto.png");
    let inspect = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_candy"))
            .arg("inspect")
            .arg(&path)
            .args(args)
            .output()
            .unwrap()
    };
    let missing = inspect(&[]);
    assert!(!missing.status.success());
    let error = String::from_utf8(missing.stderr).unwrap();
    assert_eq!(error.lines().count(), 1);
    let result = run(&["rotate", "--cw"], &source(), &path);
    assert!(result.status.success() && path.is_file());
    let saved = String::from_utf8(result.stderr).unwrap();
    assert_eq!(saved.lines().count(), 1);
    let text = inspect(&[]);
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.lines()
            .next()
            .unwrap()
            .contains("album\u{fffd}photo.png")
    );
    let json = inspect(&["--json"]);
    assert!(json.status.success());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(report["path"], path.to_str().unwrap());
}

#[test]
fn oversized_inputs_fail_before_replacing_output() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("copy.png");
    std::fs::write(&output, b"keep existing output").unwrap();
    for (extension, limit) in [
        ("png", candy_core::input::MAX_INPUT_BYTES),
        ("svg", candy_core::svg::MAX_SVG_BYTES),
    ] {
        let input = dir.path().join(format!("large.{extension}"));
        std::fs::File::create(&input)
            .unwrap()
            .set_len(limit as u64 + 1)
            .unwrap();
        let result = run(&["rotate", "--cw", "--force"], &input, &output);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("byte limit"));
        assert_eq!(std::fs::read(&output).unwrap(), b"keep existing output");
    }
}

#[test]
fn in_place_replaces_the_file_behind_a_symlink_atomically() {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("original.png");
    let link = temp.path().join("link.svg");
    std::fs::copy(source(), &real).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o644)).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let edit = |args: &[&str], path: &Path| {
        Command::new(env!("CARGO_BIN_EXE_candy"))
            .args(args)
            .arg(path)
            .arg("--in-place")
            .output()
            .unwrap()
    };
    let result = edit(&["rotate", "--cw"], &link);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(std::fs::read_link(&link).unwrap(), real);
    assert_eq!(candy_macos::load(&real).unwrap().dimensions(), (660, 1000));
    assert_eq!(
        std::fs::metadata(&real).unwrap().permissions().mode() & 0o777,
        0o644
    );
    assert!(edit(&["rotate", "--ccw"], &real).status.success());
    assert_eq!(
        candy_macos::load(&real).unwrap().dimensions(),
        (1000, 660),
        "a second in-place edit does not need --force"
    );
    let result = edit(
        &["crop", "--rect", "0,0,10,10"],
        &temp.path().join("missing.png"),
    );
    assert!(!result.status.success());
    assert!(
        std::fs::read_dir(temp.path()).unwrap().count() == 2,
        "no stray temp files"
    );
}
#[test]
fn redirected_display_has_no_graphics_escape_codes() {
    let result = Command::new(env!("CARGO_BIN_EXE_candy"))
        .arg(source())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--display gui"));
}
#[test]
fn text_mosaic_changes_pixels_without_changing_dimensions() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("redacted.png");
    let result = run(&["mosaic", "--text"], &source(), &output);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let original = candy_macos::load(&source()).unwrap();
    let edited = candy_macos::load(&output).unwrap();
    assert_eq!(original.dimensions(), edited.dimensions());
    assert_ne!(original, edited);
}

#[test]
fn quality_options_encode_and_invalid_combinations_never_replace_output() {
    let temp = tempfile::tempdir().unwrap();
    for (ext, mode) in [("jpg", vec![]), ("webp", vec!["--webp-mode", "lossy"])] {
        let mut sizes = Vec::new();
        for quality in ["1", "100"] {
            let path = temp.path().join(format!("quality-{quality}.{ext}"));
            let mut args = vec!["resize", "--width", "128", "--quality", quality];
            args.extend_from_slice(&mode);
            let result = run(&args, &source(), &path);
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(candy_macos::load(&path).unwrap().width(), 128);
            sizes.push(std::fs::metadata(&path).unwrap().len());
        }
        assert!(sizes[0] < sizes[1]);
    }
    for (ext, flags) in [
        ("png", vec!["--quality", "80"]),
        ("jpg", vec!["--quality", "0"]),
        ("jpg", vec!["--quality", "101"]),
        ("jpg", vec!["--quality", "80.5"]),
        ("jpg", vec!["--webp-mode", "lossy"]),
        ("webp", vec!["--quality", "80"]),
        ("webp", vec!["--quality", "80", "--webp-mode", "lossless"]),
        ("webp", vec!["--webp-mode", "invalid"]),
    ] {
        let path = temp.path().join(format!("existing.{ext}"));
        std::fs::write(&path, b"keep me").unwrap();
        let mut args = vec!["resize", "--width", "128", "--force"];
        args.extend(flags);
        assert!(!run(&args, &source(), &path).status.success());
        assert_eq!(std::fs::read(&path).unwrap(), b"keep me");
    }
    let path = temp.path().join("in-place.jpg");
    assert!(
        run(&["resize", "--width", "128"], &source(), &path)
            .status
            .success()
    );
    let before = std::fs::read(&path).unwrap();
    // --force cannot permit writing the input, including with new options.
    assert!(
        !run(
            &["rotate", "--cw", "--force", "--quality", "20"],
            &path,
            &path
        )
        .status
        .success()
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let result = Command::new(env!("CARGO_BIN_EXE_candy"))
        .args(["rotate", "--cw", "--in-place", "--quality", "20"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(candy_macos::load(&path).unwrap().height(), 128);
}

/// Runs a forced edit whose output names the input under another path and
/// returns the temp dir, input and alias for alias-specific checks.
fn force_output_to_alias(
    make_alias: fn(&Path, &Path) -> std::io::Result<()>,
    message: &str,
) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let src = temp.path().join("original.png");
    // A .png alias keeps format validation from rejecting it first.
    let alias = temp.path().join("alias.png");
    std::fs::copy(source(), &src).unwrap();
    make_alias(&src, &alias).unwrap();
    let original = std::fs::read(&src).unwrap();
    let result = run(&["rotate", "--cw", "--force"], &src, &alias);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
    assert_eq!(std::fs::read(&src).unwrap(), original);
    (temp, src, alias)
}

#[test]
fn force_never_replaces_the_original_through_a_hard_link() {
    use std::os::unix::fs::MetadataExt;
    let (_temp, src, alias) = force_output_to_alias(
        |src, alias| std::fs::hard_link(src, alias),
        "Output refers to the original image",
    );
    let (a, b) = (
        std::fs::metadata(&src).unwrap(),
        std::fs::metadata(&alias).unwrap(),
    );
    assert_eq!((a.dev(), a.ino()), (b.dev(), b.ino()));
    assert_eq!(a.nlink(), 2);
}

#[test]
fn force_never_replaces_the_original_through_a_symlink() {
    let (_temp, src, alias) = force_output_to_alias(
        |src, alias| std::os::unix::fs::symlink(src, alias),
        "Choose a different output file to preserve the original",
    );
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read_link(&alias).unwrap(), src);
}

/// Rewrites the frame header of a baseline or progressive JPEG.
fn set_jpeg_dimensions(jpeg: &mut [u8], width: u16, height: u16) {
    assert_eq!(jpeg[..2], [0xff, 0xd8], "missing SOI");
    let mut at = 2;
    loop {
        assert_eq!(jpeg[at], 0xff, "expected a marker at {at}");
        while jpeg[at] == 0xff {
            at += 1;
        }
        let marker = jpeg[at];
        let segment = at - 1;
        assert_ne!(marker, 0xda, "reached SOS without a frame header");
        let length = usize::from(u16::from_be_bytes([jpeg[at + 1], jpeg[at + 2]]));
        if matches!(marker, 0xc0 | 0xc2) {
            // FF Cn, length (2), precision (1), height (2), width (2)
            jpeg[segment + 5..segment + 7].copy_from_slice(&height.to_be_bytes());
            jpeg[segment + 7..segment + 9].copy_from_slice(&width.to_be_bytes());
            return;
        }
        at += 1 + length;
    }
}

#[test]
fn inspect_reports_headers_of_an_image_over_the_pixel_limit() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("huge.jpg");
    let mut jpeg = std::fs::read(source().with_file_name("sample.jpg")).unwrap();
    set_jpeg_dimensions(&mut jpeg, 10_000, 10_000);
    std::fs::write(&path, jpeg).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_candy"))
        .arg("inspect")
        .arg(&path)
        .arg("--json")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["format"], "JPEG");
    assert_eq!(report["width"], 10_000);
    assert_eq!(report["height"], 10_000);
    assert!(report["pixels"].is_null());
    let error = report["pixels_error"].as_str().unwrap();
    assert!(
        error.contains("Image exceeds the 64-megapixel limit"),
        "{error}"
    );
}
