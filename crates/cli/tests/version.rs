use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version_prints_the_package_version_and_exits_zero() {
    let expected = format!("parabok {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-V"] {
        let out = run(&[flag]);
        assert!(out.status.success(), "{flag} failed");
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{flag}");
        assert!(out.stderr.is_empty(), "{flag} wrote to stderr");
    }
}

#[test]
fn version_needs_no_repository_and_no_subcommand() {
    let dir = std::env::temp_dir().join("parabok-version-no-repo");
    std::fs::create_dir_all(&dir).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .current_dir(&dir)
        .arg("--version")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(!dir.join(".parabok").exists());
}

