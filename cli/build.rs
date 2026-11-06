use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Track the real Git paths, including linked worktrees and packed tags.
    let mut paths = vec!["HEAD".to_owned(), "packed-refs".into(), "refs/tags".into()];
    if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"]) {
        paths.push(reference);
    }
    for path in paths {
        if let Some(path) = git(&["rev-parse", "--git-path", &path]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let version = match git(&["describe", "--tags", "--always"]) {
        Some(description) => format!("{version} ({description})"),
        None => version,
    };
    println!("cargo:rustc-env=WEBJIT_BUILD_VERSION={version}");
}
