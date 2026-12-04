use std::path::PathBuf;
use std::process::Command;

fn ct() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ct"))
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn check_accepts_hello_example() {
    let output = Command::new(ct())
        .arg("check")
        .arg(root().join("examples/hello.ct"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn run_accepts_io_example_and_prints_output() {
    let output = Command::new(ct())
        .arg("run")
        .arg(root().join("examples/io.ct"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(42));
    assert!(String::from_utf8_lossy(&output.stdout).contains("hello from C Tesseract"));
}

#[test]
fn diagnostics_reject_unknown_name() {
    let output = Command::new(ct())
        .arg("check")
        .arg(root().join("tests/diagnostics/unknown.ct"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("CT3006"));
}
