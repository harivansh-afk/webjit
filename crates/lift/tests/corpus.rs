use std::{fs, path::PathBuf};

use webjit_core::{Node, Tree};
use webjit_lift::{compact, tree_from_raw};
use serde_json::Value;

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
        let header = format!("url {}\ntitle {}\n", tree.url, webjit_core::quote(&tree.title));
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

#[test]
#[ignore = "regenerates docs/CORPUS.md from checked-in fixtures"]
fn corpus_report() {
    let fixtures = fixtures();
    let mut report = String::from("# Page corpus\n\nCaptured with the worktree release binary against Chrome on port 19222, in a dedicated background `WEBJIT_SESSION=corpus` tab; the tab was closed after capture. No login or model calls. Raw fixtures contain public page content and CDP accessibility metadata. Captures are point-in-time observations, not live-site assertions. Iframe fixtures cover the main-frame iframe node; `getFullAXTree` does not recursively capture child-frame documents. Dynamic loading is captured before pressing Start.\n\nRegenerate: `cargo test -p webjit-lift -- --ignored corpus_report`\n\nCharacters are Unicode scalar values; tokens are chars/4 (rounded up). Both compact modes use a 1500 token budget. Landmarks count main/navigation/banner/contentinfo/search/form. Tables count real `table` roles; lists count `list` roles.\n\n| Fixture | URL | Bytes | Raw AX nodes | Tree nodes | Compact chars | Est. tokens | Interactive chars | Landmarks | Tables | Lists |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    let mut largest = Vec::new();
    let mut no_main = Vec::new();
    for (slug, raw, tree) in &fixtures {
        let nodes: Vec<_> = tree.root.walk().collect();
        let chars = compact(tree, 1500, false).chars().count();
        let interactive = compact(tree, 1500, true).chars().count();
        let landmarks = nodes
            .iter()
            .filter(|n| {
                [
                    "main",
                    "navigation",
                    "banner",
                    "contentinfo",
                    "search",
                    "form",
                ]
                .contains(&n.role.as_str())
            })
            .count();
        let tables = nodes.iter().filter(|n| n.role == "table").count();
        let lists = nodes.iter().filter(|n| n.role == "list").count();
        let bytes = fs::metadata(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("fixtures/{slug}.json")),
        )
        .unwrap()
        .len();
        report.push_str(&format!("| {slug} | {} | {bytes} | {} | {} | {chars} | {} | {interactive} | {landmarks} | {tables} | {lists} |\n", tree.url, raw["ax"]["nodes"].as_array().unwrap().len(), nodes.len(), chars.div_ceil(4)));
        largest.push((bytes, slug));
        if !nodes.iter().any(|n| n.role == "main") {
            no_main.push(slug.as_str());
        }
    }
    largest.sort_by(|a, b| b.cmp(a));
    report.push_str("\n## Largest pages\n\nBy raw fixture bytes:\n\n");
    for (bytes, slug) in largest.into_iter().take(5) {
        report.push_str(&format!("- {slug}: {bytes} bytes\n"));
    }
    report.push_str(&format!(
        "\n## Pages with no main landmark\n\n{}\n",
        no_main.join(", ")
    ));
    report.push_str("\n## Skipped pages\n\n");
    let manifest: Value = serde_json::from_str(
        &fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/manifest.json"),
        )
        .unwrap(),
    )
    .unwrap();
    for entry in manifest
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["status"] == "skipped")
    {
        report.push_str(&format!(
            "- {}: {}\n",
            entry["url"].as_str().unwrap(),
            entry["reason"].as_str().unwrap().replace('\n', " ")
        ));
    }
    report.push_str(include_str!("corpus-notes.md"));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/CORPUS.md");
    if let Ok(old) = fs::read_to_string(&path) {
        if let Some((_, apc)) = old.split_once("\n## Annotated page content source") {
            report.push_str("\n## Annotated page content source");
            report.push_str(apc);
        }
    }
    fs::write(path, report).unwrap();
}

/// Live, model-free APC/AX comparison. Includes the previously oversized Linux URL.
/// WEBJIT_SESSION=apc-lift cargo test -p webjit-lift --test corpus apc_parity -- --ignored --nocapture
#[tokio::test]
#[ignore = "requires running Chrome, network, and rewrites the APC report"]
async fn apc_parity() -> anyhow::Result<()> {
    use webjit_cdp::Browser;
    use serde_json::json;
    use std::{
        collections::BTreeSet,
        time::{Duration, Instant},
    };
    fn interactive(t: &Tree) -> BTreeSet<(String, String)> {
        t.root
            .walk()
            .filter(|n| {
                ["button", "link", "textbox", "combobox", "checkbox"].contains(&n.role.as_str())
            })
            .map(|n| (n.role.clone(), n.name.clone()))
            .collect()
    }
    assert_eq!(std::env::var("WEBJIT_SESSION").as_deref(), Ok("apc-lift"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Value = serde_json::from_str(&fs::read_to_string(
        root.join("crates/lift/fixtures/manifest.json"),
    )?)?;
    let browser =
        Browser::connect(&std::env::var("WEBJIT_CDP").unwrap_or("http://127.0.0.1:19222".into()))
            .await?;
    let mut report = String::from("\n## Live APC parity\n\nSet overlap is Jaccard: intersection / union of exact `(role, name)` pairs for button, link, textbox, combobox and checkbox; empty/empty is 100%. Both full lifters timed on the same loaded page, without model calls. Includes all 33 manifest URLs, including previously skipped Linux. Timings include CDP, decoding and mapping. AX is main-frame only; APC includes iframe descendants. Failed pages count against the 28-page gate.\n\n| Page | AX ms | APC ms | Interactive overlap % | APC iframe nodes | AX only | APC only |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    let mut details = String::from("\n### Differences\n\n");
    let mut passed = 0;
    let mut timings = Vec::new();
    for (index, entry) in manifest.as_array().unwrap().iter().enumerate() {
        let slug = entry["slug"].as_str().unwrap();
        let url = entry["url"].as_str().unwrap();
        let target = browser.new_target("about:blank", true).await?;
        let result: anyhow::Result<_> = async {
            let page = browser.attach(&target).await?;
            let navigation = page.cmd("Page.navigate", json!({"url":url})).await?;
            anyhow::ensure!(
                navigation["errorText"].is_null(),
                "navigation error: {}",
                navigation["errorText"]
            );
            // Bounded readiness wait, then a fixed hydration allowance for both sources.
            for _ in 0..100 {
                if page
                    .eval("location.href !== 'about:blank' && document.readyState === 'complete' ? 'complete' : 'loading'")
                    .await
                    .ok()
                    .as_ref()
                    .and_then(Value::as_str)
                    == Some("complete")
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            page.eval("window.name = 'apc-lift'").await?;
            let ax;
            let apc;
            let ax_ms;
            let apc_ms;
            if index % 2 == 0 {
                let at = Instant::now();
                ax = webjit_lift::ax_snapshot(&page).await?;
                ax_ms = at.elapsed().as_secs_f64() * 1000.;
                let at = Instant::now();
                apc = webjit_lift::apc::snapshot(&page).await?;
                apc_ms = at.elapsed().as_secs_f64() * 1000.;
            } else {
                let at = Instant::now();
                apc = webjit_lift::apc::snapshot(&page).await?;
                apc_ms = at.elapsed().as_secs_f64() * 1000.;
                let at = Instant::now();
                ax = webjit_lift::ax_snapshot(&page).await?;
                ax_ms = at.elapsed().as_secs_f64() * 1000.;
            }
            anyhow::ensure!(
                ax.url.starts_with("http"),
                "navigation did not reach an HTTP page"
            );
            Ok((ax, apc, ax_ms, apc_ms))
        }
        .await;
        browser.close_target(&target).await?;
        match result {
            Ok((ax, apc, ax_ms, apc_ms)) => {
                let a = interactive(&ax);
                let b = interactive(&apc);
                let union = a.union(&b).count();
                let overlap = if union == 0 {
                    100.
                } else {
                    a.intersection(&b).count() as f64 / union as f64 * 100.
                };
                if overlap >= 95. {
                    passed += 1;
                }
                timings.push(apc_ms);
                let missing: Vec<_> = a.difference(&b).collect();
                let extra: Vec<_> = b.difference(&a).collect();
                let row = format!(
                    "| {slug} | {ax_ms:.1} | {apc_ms:.1} | {overlap:.1} | {} | {} | {} |\n",
                    apc.root.walk().filter(|n| n.role == "frame").count(),
                    missing.len(),
                    extra.len()
                );
                print!("{row}");
                report.push_str(&row);
                if overlap < 95. {
                    details.push_str(&format!(
                        "- **{slug}**: AX-only {missing:?}; APC-only {extra:?}\n"
                    ));
                }
            }
            Err(error) => {
                report.push_str(&format!("| {slug} | error | error | 0 | 0 | — | — |\n"));
                details.push_str(&format!("- **{slug}**: {error:#}\n"));
                eprintln!("{slug}: {error:#}");
            }
        }
    }
    timings.sort_by(f64::total_cmp);
    let median = timings
        .get(timings.len() / 2)
        .copied()
        .unwrap_or(f64::INFINITY);
    report.push_str(&format!("\n{passed}/33 pages reach 95%; median APC {median:.1} ms. Order alternates AX-first/APC-first.\n"));
    // Full differences go in a separate evidence file to keep CORPUS readable.
    fs::write(root.join("docs/evidence/apc-diffs.md"), details)?;
    report.push_str("\nExact differing pairs: [APC differences](evidence/apc-diffs.md).\n");
    let path = root.join("docs/CORPUS.md");
    let old = fs::read_to_string(&path)?;
    fs::write(
        path,
        format!(
            "{}{}",
            old.split("\n## Live APC parity").next().unwrap(),
            report
        ),
    )?;
    assert!(passed >= 28, "only {passed}/33 pages reach 95% overlap");
    assert!(median < 80., "median APC {median:.1} ms exceeds 80 ms");
    Ok(())
}
