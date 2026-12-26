use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;

#[test]
fn prints_terminal_qr_and_writes_svg_file() {
    Command::cargo_bin("cli-qr-generator")
        .unwrap()
        .arg("https://github.com/jmjlabs")
        .assert()
        .success()
        .stdout(predicate::str::is_empty().not());

    let svg_file = NamedTempFile::new().unwrap();
    Command::cargo_bin("cli-qr-generator")
        .unwrap()
        .args([
            "https://github.com/jmjlabs",
            "-e",
            "h",
            "--svg",
            svg_file.path().to_str().unwrap(),
        ])
        .assert()
        .success();

    let svg = std::fs::read_to_string(svg_file.path()).unwrap();
    assert!(svg.contains("<svg") && svg.contains("crispEdges"));
}
