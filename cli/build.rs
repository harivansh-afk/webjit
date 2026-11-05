fn main() {
    println!("cargo:rerun-if-env-changed=WEBJIT_COMMIT");
    // Packaged sources have no Git metadata; the packager supplies provenance.
    if let Ok(revision) = std::env::var("WEBJIT_COMMIT") {
        println!("cargo:rustc-env=WEBJIT_COMMIT={revision}");
        return;
    }
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git commit provenance");
    assert!(output.status.success(), "cannot determine webjit commit");
    println!(
        "cargo:rustc-env=WEBJIT_COMMIT={}",
        String::from_utf8(output.stdout).unwrap().trim()
    );
    // Resolve worktree HEAD and its branch ref, not the main checkout's HEAD.
    let branch = std::process::Command::new("git")
        .args(["symbolic-ref", "-q", "HEAD"])
        .output()
        .unwrap();
    let branch = String::from_utf8_lossy(&branch.stdout);
    for name in ["HEAD", branch.trim()] {
        if name.is_empty() {
            continue;
        }
        if let Ok(out) = std::process::Command::new("git")
            .args(["rev-parse", "--git-path", name])
            .output()
        {
            println!(
                "cargo:rerun-if-changed={}",
                String::from_utf8_lossy(&out.stdout).trim()
            );
        }
    }
}
