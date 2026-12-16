//! The real git in a scratch repository, out of reach of the host's
//! configuration and hooks and of the calling process's git state.
use super::process::{Command, Output};
use std::{env, fs, path::Path};

/// `command`, which runs git or a script that does, without any inherited
/// `GIT_*` variable, since one can name another repository, work tree or
/// index, and without the host's git configuration files.
pub(crate) fn isolated(command: &mut Command) -> &mut Command {
    for (key, _) in env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(key);
        }
    }
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
}

/// Run git with `arguments` in `root`. The command must succeed.
pub(crate) fn git(root: &Path, arguments: &[&str]) -> Output {
    let hooks = root.join("empty-hooks");
    fs::create_dir_all(&hooks).unwrap();
    let result = isolated(&mut Command::new("git"))
        .current_dir(root)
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
