use std::process::{Command, Output};

fn accord(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_accord")).args(args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn help_lists_every_command() {
    let output = accord(&["--help"]);
    assert!(output.status.success());
    for name in ["run", "compare", "expect", "classify", "report"] {
        assert!(text(&output.stdout).contains(&format!("\n  {name} ")), "{name}");
    }
}

#[test]
fn planned_commands_fail_clearly() {
    let output = accord(&["run", "--engine", "engines/zend/engine.toml", "-o", "results.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("planned for M1"));
}
