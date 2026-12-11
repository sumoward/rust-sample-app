use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_rust-sample-app");

#[test]
fn counts_from_stdin_with_or_without_a_dash() {
    for args in [None, Some("-")] {
        let mut child = Command::new(BIN)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"hello world\n")
            .unwrap();

        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, b"Lines: 1\nWords: 2\nCharacters: 12\n");
    }
}

#[test]
fn counts_from_a_file() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.txt");
    let output = Command::new(BIN).arg(file).output().unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"Lines: 2\nWords: 4\nCharacters: 21\n");
}

#[test]
fn reports_an_unreadable_file() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.txt/missing");
    let output = Command::new(BIN).arg(file).output().unwrap();

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Could not read"));
}
