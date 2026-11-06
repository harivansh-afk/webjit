use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use url::Url;
use webjit_core::{Node, Tree};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PageType {
    pub id: String,
    pub label: String,
    pub url_template: String,
    pub landmarks: Vec<String>,
    pub forms: Vec<String>,
    pub repeated: Vec<String>,
    pub fields: Vec<String>,
}

/// Host-free path and query-key shape. Selector values that change page semantics
/// stay literal; content identifiers and search text never enter the graph.
pub fn url_template(raw: &str, platform: Option<&str>) -> String {
    let Ok(u) = Url::parse(raw) else {
        return String::new();
    };
    let mut parts = Vec::new();
    let segments: Vec<_> = u.path().split('/').filter(|s| !s.is_empty()).collect();
    for (i, s) in segments.iter().enumerate() {
        let lower = s.to_lowercase();
        parts.push(
            if platform == Some("mediawiki") && i > 0 && segments[0] == "wiki" {
                if matches!(lower.as_str(), "main_page" | "mediawiki") {
                    "{main}".into()
                } else if lower.starts_with("special:search") {
                    "Special:Search".into()
                } else {
                    "{title}".into()
                }
            } else if (i > 0
                && matches!(segments[i - 1], "product" | "products" | "posts" | "items"))
                || s.chars().all(|c| c.is_ascii_digit())
            {
                "{id}".into()
            } else if i + 1 == segments.len()
                && !matches!(
                    lower.as_str(),
                    "search"
                        | "login"
                        | "signin"
                        | "products"
                        | "posts"
                        | "index.php"
                        | "api.php"
                        | "wp-json"
                        | "category"
                        | "tag"
                        | "shop"
                        | "cart"
                )
            {
                "{slug}".into()
            } else {
                lower
            },
        );
    }
    let query: BTreeSet<_> = u
        .query_pairs()
        .map(|(k, v)| {
            let value = if matches!(k.as_ref(), "action" | "title")
                && matches!(
                    v.as_ref(),
                    "view" | "query" | "Special:Search" | "Main_Page"
                ) {
                v.into_owned()
            } else {
                format!("{{{k}}}")
            };
            format!("{k}={value}")
        })
        .collect();
    format!(
        "/{}{}",
        parts.join("/"),
        if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.into_iter().collect::<Vec<_>>().join("&"))
        }
    )
}

fn query_control(n: &Node) -> bool {
    n.role == "searchbox"
        || (matches!(n.role.as_str(), "textbox" | "combobox")
            && n.name.to_lowercase().contains("search"))
}

/// A deliberately coarse structural projection: content text, sibling counts,
/// framework wrappers, refs and host chrome cannot split a type. Known platforms
/// normalize their main/search landmarks across themes and language editions.
pub fn page_type(tree: &Tree, platform: Option<&str>) -> PageType {
    let u = Url::parse(&tree.url).ok();
    let path = u
        .as_ref()
        .map(|u| u.path().to_lowercase())
        .unwrap_or_default();
    let query: Vec<_> = u
        .as_ref()
        .map(|u| {
            u.query_pairs()
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect()
        })
        .unwrap_or_default();
    let main = tree
        .root
        .walk()
        .find(|n| n.role == "main")
        .or_else(|| tree.root.walk().find(|n| n.role == "article"))
        .unwrap_or(&tree.root);
    let search = path.contains("special:search")
        || path.ends_with("/search")
        || query
            .iter()
            .any(|(k, v)| matches!(k.as_str(), "search" | "s" | "q") && !v.is_empty())
        || query
            .iter()
            .any(|(k, v)| k == "title" && v == "Special:Search");
    let login = path.contains("login")
        || path.contains("signin")
        || main
            .walk()
            .any(|n| n.is_control() && n.name.to_lowercase().contains("password"));
    let has_rows = main
        .walk()
        .any(|n| matches!(n.role.as_str(), "list" | "table" | "grid") && n.children.len() > 1);
    let product = path.contains("/product/") || path.contains("/products/");
    let home = path == "/"
        || (platform == Some("mediawiki")
            && matches!(path.as_str(), "/wiki/main_page" | "/wiki/mediawiki"));
    let label = if login {
        "login"
    } else if search {
        "search results"
    } else if home {
        "main page"
    } else if product {
        "product detail"
    } else if platform == Some("mediawiki")
        || main.role == "article"
        || main.walk().any(|n| n.role == "paragraph")
    {
        "article"
    } else if has_rows {
        "listing"
    } else {
        "detail"
    };
    let known = matches!(platform, Some("mediawiki" | "wordpress"));
    let mut landmarks = BTreeSet::new();
    if known {
        landmarks.insert("main".to_string());
    } else {
        fn skeleton(n: &Node, path: &str, out: &mut BTreeSet<String>, depth: usize) {
            if depth > 64 {
                return;
            }
            let semantic = matches!(
                n.role.as_str(),
                "main" | "article" | "form" | "search" | "dialog" | "region"
            );
            let next = if semantic {
                format!("{path}/{}", n.role)
            } else {
                path.into()
            };
            if semantic {
                out.insert(next.clone());
            }
            for c in &n.children {
                skeleton(c, &next, out, depth + 1);
            }
        }
        skeleton(main, "", &mut landmarks, 0);
    }
    let mut forms = BTreeSet::new();
    for form in main
        .walk()
        .filter(|n| matches!(n.role.as_str(), "form" | "search"))
    {
        let controls: Vec<_> = form.walk().filter(|n| n.is_control()).collect();
        if platform == Some("mediawiki")
            && !controls.is_empty()
            && controls.iter().all(|n| {
                n.role == "radio"
                    && matches!(
                        n.name.to_lowercase().as_str(),
                        "small" | "standard" | "large" | "wide" | "automatic" | "light" | "dark"
                    )
            })
        {
            continue;
        }
        let controls: BTreeSet<_> = form
            .walk()
            .filter(|n| n.is_control())
            .map(|n| {
                if query_control(n) {
                    "query".into()
                } else {
                    n.role.clone()
                }
            })
            .collect();
        if !controls.is_empty() {
            forms.insert(controls.into_iter().collect::<Vec<_>>().join("+"));
        }
    }
    if tree.root.walk().any(query_control) {
        forms.insert("query".into());
    }
    // MediaWiki/WordPress expose search outside main under different theme wrappers.
    if known {
        forms.retain(|s| s != "textbox" && s != "combobox");
    }
    let mut repeated = BTreeSet::new();
    if matches!(label, "search results" | "listing") {
        for n in main
            .walk()
            .filter(|n| matches!(n.role.as_str(), "list" | "table" | "grid"))
        {
            let shapes: BTreeSet<_> = n
                .children
                .iter()
                .filter(|n| matches!(n.role.as_str(), "listitem" | "row" | "rowgroup"))
                .map(|n| {
                    let roles: BTreeSet<_> = n
                        .walk()
                        .filter(|n| matches!(n.role.as_str(), "link" | "cell" | "image" | "button"))
                        .map(|n| n.role.as_str())
                        .collect();
                    format!(
                        "{}:{}",
                        n.role,
                        roles.into_iter().collect::<Vec<_>>().join("+")
                    )
                })
                .collect();
            repeated.extend(shapes);
        }
        // Known products present the same rows as divs or lists in different themes.
        if known {
            repeated = BTreeSet::from(["row:link".to_string()]);
        }
    }
    let template = url_template(&tree.url, platform);
    let landmarks: Vec<_> = landmarks.into_iter().collect();
    let forms: Vec<_> = forms.into_iter().collect();
    let repeated: Vec<_> = repeated.into_iter().collect();
    let signature =
        serde_json::to_vec(&(1, platform, label, &template, &landmarks, &forms, &repeated))
            .unwrap();
    let mut fields = Vec::new();
    if !tree.title.is_empty() || main.walk().any(|n| n.role == "heading") {
        fields.push("title".into());
    }
    if main.walk().any(|n| n.role == "paragraph") {
        fields.push("paragraph".into());
    }
    if main.walk().any(|n| n.role == "link" && n.href.is_some()) {
        fields.push("url".into());
    }
    PageType {
        id: format!("g1_{:x}", Sha256::digest(signature)),
        label: label.into(),
        url_template: template,
        landmarks,
        forms,
        repeated,
        fields,
    }
}

/// Preserve the runtime's access-wall guard while excluding a navigational
/// announcement about a future CAPTCHA policy. Such a link is not a challenge;
/// imperative links, controls, headings and all other body evidence still count.
pub fn blocked_page(tree: &Tree) -> Option<String> {
    let reason = webjit_core::blocked_tree(tree)?;
    if reason != "captcha" {
        return Some(reason);
    }
    fn prune(n: &mut Node) {
        n.children.retain(|c| {
            !(c.role == "link"
                && c.name.to_lowercase().contains("captcha")
                && c.name.to_lowercase().contains("will be required"))
        });
        for c in &mut n.children {
            prune(c);
        }
    }
    let mut checked = tree.clone();
    prune(&mut checked.root);
    webjit_core::blocked_tree(&checked)
}
