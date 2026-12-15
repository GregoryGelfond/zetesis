//! The real git in a scratch repository, out of reach of the host's
//! configuration and hooks.
use super::process::{Command, Output};
use std::{fs, path::Path};

/// Run git with `arguments` in `root`. The command must succeed.
pub(crate) fn git(root: &Path, arguments: &[&str]) -> Output {
    let hooks = root.join("empty-hooks");
    fs::create_dir_all(&hooks).unwrap();
    let result = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            &format!("core.hooksPath={}", hooks.display()),
            "-c",
            "commit.gpgsign=false",
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
        ])
        .args(arguments)
        .bounded_output();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    result
}
