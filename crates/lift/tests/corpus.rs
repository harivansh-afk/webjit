use std::{fs, path::PathBuf};

use serde_json::Value;
use webjit_core::{Node, Tree};
use webjit_lift::{compact, tree_from_raw};

fn fixtures() -> Vec<(String, Value, Tree)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap();
    let mut out = Vec::new();
    for entry in manifest.as_array().unwrap() {
        if entry["status"] != "captured" {
            continue;
        }
        let slug = entry["slug"].as_str().unwrap();
        let path = dir.join(format!("{slug}.json"));
        assert!(
            fs::metadata(&path).unwrap().len() <= 8_000_000,
            "{slug}: oversize"
        );
        let raw: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let tree = tree_from_raw(&raw).unwrap_or_else(|e| panic!("{slug}: {e}"));
        out.push((slug.to_owned(), raw, tree));
    }
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .filter(|n| n != "manifest.json")
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        out.len(),
        "every fixture must be in the manifest"
    );
    assert!(out.len() >= 28, "expected about thirty public pages");
    out
}

fn check_lines(slug: &str, output: &str, compact: bool) {
    for line in output.lines() {
        let mut fields = line.split_whitespace();
        let first = fields.next().unwrap_or("");
        let role = if compact
            && first.starts_with('e')
            && first[1..].chars().all(|c| c.is_ascii_digit())
        {
            assert!(
                first[1..].parse::<u64>().unwrap() < webjit_core::SYNTHETIC_REF,
                "{slug}: {line}"
            );
            fields.next().unwrap_or("")
        } else {
            first
        };
        assert!(
            ![
                "LayoutTable",
                "LayoutTableRow",
                "LayoutTableCell",
                "InlineTextBox",
                "LineBreak",
                "LabelText",
                "none",
                "presentation",
                "__splice__"
            ]
            .contains(&role),
            "{slug}: {line}"
        );
    }
}

fn repetitions(text: &str) -> Vec<String> {
    let words: Vec<_> = text.split_whitespace().collect();
    let mut found = Vec::new();
    let mut positions = std::collections::HashMap::<_, Vec<usize>>::new();
    for (i, window) in words.windows(4).enumerate() {
        positions.entry(window).or_default().push(i);
    }
    for start in 0..words.len() {
        let Some(candidates) = words.get(start..start + 4).and_then(|w| positions.get(w)) else {
            continue;
        };
        for &next in candidates {
            if next < start + 4 {
                continue;
            }
            let len = next - start;
            if len > (words.len() - start) / 2 {
                break;
            }
            if words[start..start + len] == words[start + len..start + 2 * len] {
                found.push(words[start..start + len].join(" "));
                break;
            }
        }
    }
    found
}

fn table_rows<'a>(node: &'a Node, in_table: bool, out: &mut Vec<&'a Node>) {
    let in_table = in_table || node.role == "table";
    if in_table && node.role == "row" {
        out.push(node);
    }
    for child in &node.children {
        table_rows(child, in_table, out);
    }
}

#[test]
fn corpus_invariants() {
    let mut failures = Vec::new();
    for (slug, _raw, tree) in fixtures() {
        let header = format!(
            "url {}\ntitle {}\n",
            tree.url,
            webjit_core::quote(&tree.title)
        );
        for interactive in [false, true] {
            let output = compact(&tree, 1500, interactive);
            assert!(!output.trim().is_empty(), "{slug}");
            assert!(
                output.chars().count() <= 6000 + header.chars().count(),
                "{slug}: budget"
            );
            check_lines(&slug, &output, true);
            if interactive
                && tree
                    .root
                    .walk()
                    .any(|n| ["button", "link", "textbox", "combobox"].contains(&n.role.as_str()))
            {
                assert!(
                    output.lines().any(|line| line
                        .split_whitespace()
                        .any(|w| ["button", "link", "textbox", "combobox"].contains(&w))),
                    "{slug}: missing controls"
                );
            }
        }
        let lines = tree.root.lines();
        check_lines(&slug, &lines, false);
        if tree
            .root
            .walk()
            .any(|n| n.href.as_deref().is_some_and(|h| h.starts_with("http")))
        {
            assert!(lines.contains("-> http"), "{slug}: missing link URLs");
        }
        let prose = tree.root.prose();
        assert!(!prose.contains("[hasPopup"), "{slug}: popup flags");
        // Public pages can repeat real titles, image alts, navigation and code.
        // Permit a repetition only when the same adjacent words exist in the
        // source leaf stream; aggregate accessible parent names are excluded.
        let source = tree
            .root
            .walk()
            .filter(|n| n.children.is_empty())
            .flat_map(|n| n.name.split_whitespace())
            .collect::<Vec<_>>()
            .join(" ");
        for phrase in repetitions(&prose) {
            if source.contains(&format!("{phrase} {phrase}")) {
                continue;
            }
            failures.push(format!("{slug}: repeated {phrase:?}"));
        }
        let mut rows = Vec::new();
        table_rows(&tree.root, false, &mut rows);
        for row in rows {
            let cells: Vec<_> = row
                .children
                .iter()
                .filter(|c| matches!(c.role.as_str(), "cell" | "columnheader" | "rowheader"))
                .map(|c| c.prose().replace('\n', " "))
                .filter(|s| !s.is_empty())
                .collect();
            if !cells.is_empty() {
                assert!(
                    prose.contains(&cells.join(" | ")),
                    "{slug}: missing table row {:?}",
                    cells
                );
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
