use std::process::Command;

#[test]
fn help_flag_exits_successfully_and_describes_shapes() {
    let output = Command::new(env!("CARGO_BIN_EXE_patternlab")).arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("hexagon"));
    assert!(stdout.contains("--output"));
}

#[test]
fn invalid_shape_returns_an_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_patternlab")).args(["--shape", "star"]).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported shape"));
}
