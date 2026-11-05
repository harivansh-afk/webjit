use monty::{MontyRepl, ReplProgress};
use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};

#[test]
fn generated_sdk_compatibility() {
    let run = |code: &str| {
        MontyRepl::new(
            "probe.py",
            ResourceTracker::new(ResourceLimits::default()),
            CompileOptions::default(),
        )
        .feed_start(code, vec![], PrintWriter::Disabled)
    };
    assert!(matches!(run("from dataclasses import dataclass\n@dataclass\nclass Row:\n    value: 'str | None' = None\nr = Row(value='ok')\nr.value"), Ok(ReplProgress::Complete { .. })));
    assert!(run("class Deopt(ValueError):\n    pass").is_err());
    assert!(matches!(run("class Site:\n    def search(self, q: str):\n        return [{'value': q}]\nsite = Site()\nsite.search('ok')"), Ok(ReplProgress::Complete { .. })));
}

/// Optional local acceptance: all installed atlases compile without host execution.
#[test]
#[ignore = "requires locally compiled user atlases"]
fn installed_monty_preludes() {
    let root = std::path::PathBuf::from(
        std::env::var("WEBJIT_ATLAS_DIR")
            .unwrap_or_else(|_| std::env::var("HOME").unwrap() + "/.local/share/webjit/atlas"),
    );
    let mut count = 0;
    for dir in std::fs::read_dir(root).unwrap() {
        let path = dir.unwrap().path().join("sdk.monty.py");
        if !path.exists() {
            continue;
        }
        let source = webjit_program::sdk::Sdk::load(
            &std::path::PathBuf::from(
                std::env::var("WEBJIT_ATLAS_DIR")
                    .unwrap_or_else(|_| std::env::var("HOME").unwrap() + "/.local/share/webjit/atlas"),
            ),
            &format!(
                "https://{}",
                path.parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
            ),
        )
        .unwrap()
        .unwrap()
        .source;
        let result = MontyRepl::new(
            "sdk.py",
            ResourceTracker::new(ResourceLimits::default()),
            CompileOptions::default(),
        )
        .feed_start(&source, vec![], PrintWriter::Disabled);
        assert!(
            matches!(result, Ok(ReplProgress::Complete { .. })),
            "{}: {:?}",
            path.display(),
            result.err().map(|e| e
                .error
                .to_string()
                .chars()
                .rev()
                .take(400)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>())
        );
        count += 1;
    }
    assert!(count >= 12, "expected all 12 atlases, got {count}");
}
