//! Lift a page into a typed [`Tree`] and render it within a token budget.
//!
use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result};
use serde_json::{json, Value};
use webjit_cdp::Page;
use webjit_core::{Node, Tree};

/// Roles with no meaning for a reader: dropped, children spliced into the parent.
/// Chrome's layout-table roles are presentational tables used for page layout (Hacker News).
const DROP_ROLES: &[&str] = &[
    "InlineTextBox",
    "LineBreak",
    "none",
    "presentation",
    "LabelText",
    "LayoutTable",
    "LayoutTableRow",
    "LayoutTableCell",
];
const SPLICE_UNNAMED: &[&str] = &["generic", "group", "Section", "Pre", "Div", "Span"];
pub const INTERACTIVE: &[&str] = &[
    "button",
    "link",
    "textbox",
    "searchbox",
    "combobox",
    "checkbox",
    "radio",
    "switch",
    "slider",
    "spinbutton",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "tab",
    "option",
    "listbox",
    "textarea",
    "treeitem",
    "MenuListPopup",
];
const STATE_PROPS: &[&str] = &[
    "focused",
    "disabled",
    "checked",
    "expanded",
    "selected",
    "pressed",
    "required",
    "readonly",
    "invalid",
    "modal",
    "busy",
    "multiselectable",
    "hasPopup",
];

/// Extract complete physical table rows without losing spans to AX flattening.
pub async fn table(page: &Page, backend: u64) -> Result<Value> {
    let resolved = page
        .cmd("DOM.resolveNode", json!({"backendNodeId":backend}))
        .await?;
    let oid = resolved["object"]["objectId"]
        .as_str()
        .context("table target detached; find it again")?;
    let result = page
        .cmd(
            "Runtime.callFunctionOn",
            json!({"objectId":oid,
        "functionDeclaration":include_str!("table.js"),"returnByValue":true}),
        )
        .await;
    let _ = page
        .cmd("Runtime.releaseObject", json!({"objectId":oid}))
        .await;
    let result = result?;
    if let Some(error) = result.get("exceptionDetails") {
        anyhow::bail!(
            "table extraction failed: {}; select a single table/grid container",
            error["exception"]["description"]
                .as_str()
                .unwrap_or("invalid table")
        );
    }
    webjit_core::table::merge(&result["result"]["value"]).map_err(anyhow::Error::msg)
}

/// Raw CDP material for a fixture: `{url, title, ax: Accessibility.getFullAXTree result}`.
pub async fn raw_snapshot(page: &Page) -> Result<Value> {
    let (ax, meta) = ax_material(page).await?;
    let tree = build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )?;
    Ok(
        json!({"url": meta["url"], "title": meta["title"], "completeness":completeness(&tree,None), "ax": ax}),
    )
}

/// Build a tree from fixture material produced by [`raw_snapshot`].
pub fn tree_from_raw(raw: &Value) -> Result<Tree> {
    build_tree(
        &raw["ax"],
        raw["url"].as_str().unwrap_or_default(),
        raw["title"].as_str().unwrap_or_default(),
    )
}

/// Typed overview, explicitly marked partial on very large documents.
pub async fn snapshot(page: &Page) -> Result<Tree> {
    ax_snapshot(page).await
}

/// Accessibility tree source.
pub async fn ax_snapshot(page: &Page) -> Result<Tree> {
    let (ax, meta) = ax_material(page).await?;
    let mut tree = build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )?;
    append_frames(page, &mut tree).await?;
    Ok(tree)
}

/// Complete document material for program reads. No overview or token budget.
pub async fn complete_snapshot(page: &Page) -> Result<Tree> {
    page.enable_accessibility().await?;
    let ax = page.cmd("Accessibility.getFullAXTree", json!({})).await?;
    let meta = page
        .eval("({url:location.href,title:document.title})")
        .await?;
    let mut tree = build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )?;
    append_frames(page, &mut tree).await?;
    Ok(tree)
}

async fn append_frames(page: &Page, tree: &mut Tree) -> Result<()> {
    let frames = page.cmd("Page.getFrameTree", json!({})).await?;
    let origin = frames["frameTree"]["frame"]["securityOrigin"].as_str();
    let mut pending: Vec<&Value> = frames["frameTree"]["childFrames"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    while let Some(frame) = pending.pop() {
        let id = &frame["frame"]["id"];
        let owner = page.cmd("DOM.getFrameOwner", json!({"frameId":id})).await?;
        let object = page
            .cmd(
                "DOM.resolveNode",
                json!({"backendNodeId":owner["backendNodeId"]}),
            )
            .await?;
        let oid = object["object"]["objectId"]
            .as_str()
            .context("frame owner detached; retry the read")?;
        let visible = page.cmd("Runtime.callFunctionOn", json!({"objectId":oid,"returnByValue":true,
            "functionDeclaration":"function(){return this.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !this.closest('[aria-hidden=true],[inert]')}"})).await?;
        page.cmd("Runtime.releaseObject", json!({"objectId":oid}))
            .await?;
        if visible["result"]["value"] != true {
            continue;
        }
        // Cross-origin content cannot be certified as part of this document.
        if frame["frame"]["securityOrigin"].as_str() != origin {
            if !tree.root.states.iter().any(|s| s == "partial") {
                tree.root.states.push("partial".into());
            }
            continue;
        }
        let ax = page
            .cmd("Accessibility.getFullAXTree", json!({"frameId":id}))
            .await?;
        let child = build_tree(&ax, &tree.url, "")?;
        fn attach(node: &mut Node, owner: u64, child: &Node) -> bool {
            if node.r#ref == owner {
                node.children.push(child.clone());
                return true;
            }
            node.children.iter_mut().any(|n| attach(n, owner, child))
        }
        if !attach(
            &mut tree.root,
            owner["backendNodeId"].as_u64().unwrap_or(0),
            &child.root,
        ) {
            tree.root.children.push(child.root);
        }
        pending.extend(frame["childFrames"].as_array().into_iter().flatten());
    }
    Ok(())
}

async fn ax_material(page: &Page) -> Result<(Value, Value)> {
    // Measure before AX work, which can stall Chrome on very large documents.
    let meta = page
        .eval("({url: location.href, title: document.title, elements: document.querySelectorAll('*').length})")
        .await
        .unwrap_or(Value::Null);
    if meta["elements"].as_u64().unwrap_or_default() > 20_000 {
        return Ok((bounded_ax(page, None, 192).await?, meta));
    }
    page.enable_accessibility().await?;
    let ax = page.cmd("Accessibility.getFullAXTree", json!({})).await.map_err(|error| {
        match meta["elements"].as_u64().filter(|size| *size >= 100_000) {
            Some(size) => error.context(format!("Cannot snapshot this large page ({size} DOM elements); use a smaller page, then retry")),
            None => error,
        }
    })?;
    Ok((ax, meta))
}

/// Read a selected subtree without materializing the document's full AX tree.
/// Program subtree reads have no node or token budget.
pub async fn snapshot_subtree(page: &Page, backend: u64) -> Result<Tree> {
    let (ax, meta) = tokio::try_join!(
        bounded_ax(page, Some(backend), usize::MAX),
        page.eval("({url:location.href,title:document.title})"),
    )?;
    let mut tree = build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )?;
    // AX can omit a plain container. CSS selected that physical subtree, so
    // retain its identity without inventing an interactive role or states.
    if tree.root.r#ref != backend {
        let children = if tree.root.role == "__splice__" {
            std::mem::take(&mut tree.root.children)
        } else {
            vec![tree.root]
        };
        tree.root = Node {
            r#ref: backend,
            role: "generic".into(),
            states: if ax["partial"] == true {
                vec!["partial".into()]
            } else {
                vec![]
            },
            children,
            ..Default::default()
        };
    }
    Ok(tree)
}

// Huge overviews contain only visible DOM text, avoiding even global AX cache
// initialization. Selected subtrees get exact AX semantics; controls are never
// guessed from tags. Both paths retain real backend refs and a bounded skeleton.
async fn bounded_ax(page: &Page, backend: Option<u64>, budget: usize) -> Result<Value> {
    if backend.is_some() {
        page.enable_accessibility().await?;
    }
    static NEXT_GROUP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let group = format!(
        "webjit-lift-{}",
        NEXT_GROUP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let function = format!(
        r#"function() {{
        const root = this === window ? document : this;
        const nodes = [], parents = [], pending = [{{node:root,parent:-1}}];
        let inaccessible = false;
        while(pending.length && nodes.length < {budget}) {{
          const {{node:n,parent}} = pending.pop();
          if(n.nodeType === 1 && /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE)$/.test(n.tagName)) continue;
          if(n.nodeType === 3 && !n.textContent.trim()) continue;
          const index = nodes.length;
          nodes.push(n); parents.push(parent);
          let children = Array.from(n.childNodes);
          if(n.shadowRoot) children = Array.from(n.shadowRoot.childNodes);
          if(n.tagName === 'IFRAME') {{
            try {{ if(n.contentDocument) children.push(n.contentDocument); else inaccessible = true; }}
            catch(_) {{ inaccessible = true; }}
          }}
          for(let i=children.length-1;i>=0;i--) pending.push({{node:children[i],parent:index}});
        }}
        nodes.parents = parents; nodes.partial = pending.length > 0 || inaccessible;
        return nodes;
    }}"#
    );
    let object = if let Some(backend) = backend {
        Some(
            page.cmd(
                "DOM.resolveNode",
                json!({"backendNodeId":backend,"objectGroup":group}),
            )
            .await?["object"]["objectId"]
                .as_str()
                .context("subtree detached")?
                .to_string(),
        )
    } else {
        None
    };
    let mut params = json!({"functionDeclaration":function,"objectGroup":group});
    let array = if let Some(object) = object {
        params["objectId"] = json!(object);
        page.cmd("Runtime.callFunctionOn", params).await?
    } else {
        page.cmd(
            "Runtime.evaluate",
            json!({"expression":format!("({function}).call(window)"),"objectGroup":group}),
        )
        .await?
    };
    let result = async {
        let oid = array["result"]["objectId"].as_str().context("bounded DOM traversal failed")?;
        let (props, metadata) = tokio::try_join!(
            page.cmd("Runtime.getProperties",json!({"objectId":oid,"ownProperties":true})),
            page.cmd("Runtime.callFunctionOn",json!({"objectId":oid,"functionDeclaration":r#"function(){return {parents:this.parents,partial:this.partial,title:document.title,
                texts:this.map(n => n.nodeType === 3 && n.parentElement?.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !n.parentElement.closest('[aria-hidden=true],[inert]') ? n.nodeValue : null)}}"#,"returnByValue":true})),
        )?;
        let parents = metadata["result"]["value"]["parents"].as_array().context("DOM parents")?;
        let mut tasks = tokio::task::JoinSet::new();
        let mut objects = Vec::new();
        for prop in props["result"].as_array().context("DOM nodes")? {
            if let (Some(index),Some(oid)) = (prop["name"].as_str().and_then(|n|n.parse::<usize>().ok()),prop["value"]["objectId"].as_str()) {
                objects.push((index,oid.to_string()));
            }
        }
        // Bounded concurrency prevents flooding CDP's event/response queues.
        let mut nodes = vec![Value::Null; parents.len()];
        for batch in objects.chunks(32) {
            for (index, oid) in batch {
                let (page,index,oid) = (page.clone(),*index,oid.clone());
                if backend.is_none() {
                    let text = metadata["result"]["value"]["texts"][index].as_str();
                    if index != 0 && text.is_none() { continue; }
                    let (role,name) = if index == 0 { ("RootWebArea", metadata["result"]["value"]["title"].as_str().unwrap_or_default()) }
                        else { ("StaticText",text.unwrap()) };
                    let (role,name) = (role.to_string(),name.to_string());
                    tasks.spawn(async move {
                        let node = page.cmd("DOM.describeNode",json!({"objectId":oid})).await.map(|v|
                            json!({"nodes":[{"role":{"value":role},"name":{"value":name},"backendDOMNodeId":v["node"]["backendNodeId"]}]}));
                        (index,node)
                    });
                } else {
                    tasks.spawn(async move { (index,page.cmd("Accessibility.getPartialAXTree",json!({"objectId":oid,"fetchRelatives":false})).await) });
                }
            }
            while let Some(result) = tasks.join_next().await {
                let (index,ax) = result?;
                if let Some(node) = ax?["nodes"].as_array().and_then(|ns| ns.first()) {
                    nodes[index] = node.clone();
                }
            }
        }
        // DOM ancestry provides the bounded skeleton. Only selected subtrees
        // carry semantic controls; overviews expose literal visible text.
        // Missing/ignored DOM nodes must retain children so they can be spliced.
        for (i,node) in nodes.iter_mut().enumerate() {
            if node.is_null() { *node = json!({"ignored":true}); }
            node["nodeId"] = json!(i.to_string());
            node["childIds"] = json!([]);
        }
        for (i,parent) in parents.iter().enumerate() {
            if let Some(parent) = parent.as_i64().filter(|p| *p >= 0) {
                nodes[parent as usize]["childIds"].as_array_mut().unwrap().push(json!(i.to_string()));
            }
        }
        Ok(json!({"nodes":nodes,"partial":metadata["result"]["value"]["partial"]}))
    }.await;
    let _ = page
        .cmd("Runtime.releaseObjectGroup", json!({"objectGroup":group}))
        .await;
    result
}

fn build_tree(ax: &Value, url: &str, title: &str) -> Result<Tree> {
    let nodes = ax["nodes"].as_array().context("nodes")?;
    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    let mut has_parent: HashSet<&str> = HashSet::new();
    for n in nodes {
        if let Some(id) = n["nodeId"].as_str() {
            by_id.insert(id, n);
        }
        for c in n["childIds"].as_array().into_iter().flatten() {
            if let Some(c) = c.as_str() {
                has_parent.insert(c);
            }
        }
    }
    let root_id = nodes
        .iter()
        .find(|n| {
            n["nodeId"]
                .as_str()
                .map(|i| !has_parent.contains(i))
                .unwrap_or(false)
        })
        .and_then(|n| n["nodeId"].as_str())
        .context("no root")?;
    let mut counter = 1_000_000_u64;
    let mut root = build(root_id, &by_id, &mut counter).unwrap_or_default();
    if ax["partial"] == true {
        root.states.push("partial".into());
    }
    Ok(Tree {
        url: url.to_string(),
        title: title.to_string(),
        root,
    })
}

fn build(id: &str, by_id: &HashMap<&str, &Value>, counter: &mut u64) -> Option<Node> {
    let n = by_id.get(id)?;
    let role = n["role"]["value"].as_str().unwrap_or("generic").to_string();
    let mut children = Vec::new();
    for c in n["childIds"].as_array().into_iter().flatten() {
        if let Some(cid) = c.as_str() {
            if let Some(child) = build(cid, by_id, counter) {
                if child.role == "__splice__" {
                    children.extend(child.children);
                } else {
                    children.push(child);
                }
            }
        }
    }
    let ignored = n["ignored"].as_bool().unwrap_or(false);
    if ignored || DROP_ROLES.contains(&role.as_str()) {
        return Some(Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        });
    }
    let mut name = n["name"]["value"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    if role == "checkbox"
        && name.contains('|')
        && name
            .split('|')
            .next()
            .is_some_and(|v| v.parse::<f64>().is_ok())
    {
        if let Some(label) = n["description"]["value"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
        {
            name = label.trim().to_string();
        } else if let Some(label) = children
            .iter()
            .find(|c| c.role == "text" && !c.name.is_empty())
        {
            name = label.name.clone();
        }
    }
    // AX exposes number/range values as JSON numbers, text/select values as strings.
    let value = match &n["value"]["value"] {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let mut href = None;
    let mut states = Vec::new();
    for p in n["properties"].as_array().into_iter().flatten() {
        let pname = p["name"].as_str().unwrap_or_default();
        let pv = &p["value"]["value"];
        if pname == "url" {
            href = pv.as_str().map(str::to_string);
        } else if STATE_PROPS.contains(&pname) {
            match pv {
                Value::Bool(true) => states.push(pname.to_string()),
                Value::Bool(false)
                    if matches!(
                        pname,
                        "disabled" | "checked" | "pressed" | "selected" | "expanded"
                    ) =>
                {
                    states.push(format!("{pname}=false"))
                }
                Value::String(s)
                    if s == "false"
                        && matches!(pname, "checked" | "pressed" | "selected" | "expanded") =>
                {
                    states.push(format!("{pname}=false"))
                }
                Value::String(s) if s != "false" && s != "none" => states.push(if s == "true" {
                    pname.to_string()
                } else {
                    format!("{pname}={s}")
                }),
                _ => {}
            }
        } else if pname == "hidden" && pv.as_bool() == Some(true) {
            return Some(Node {
                role: "__splice__".into(),
                children: vec![],
                ..Default::default()
            });
        }
    }
    if INTERACTIVE.contains(&role.as_str())
        && !states
            .iter()
            .any(|s| s == "disabled" || s == "disabled=false")
    {
        states.push("disabled=false".into());
    }
    if name.is_empty() && value.is_none() && SPLICE_UNNAMED.contains(&role.as_str()) {
        return Some(Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        });
    }
    let r = n["backendDOMNodeId"].as_u64().unwrap_or_else(|| {
        *counter += 1;
        *counter
    });
    let role = match role.as_str() {
        "StaticText" => "text".to_string(),
        "RootWebArea" => "document".to_string(),
        other => other.to_string(),
    };
    Some(Node {
        r#ref: r,
        role,
        name,
        value,
        href,
        states,
        children,
    })
}

/// One line of page structure so programs read the right container instead of guessing:
/// `structure: main, navigation x2, banner | tables: 1 (30 rows) | lists: 2 (12, 5 items) |
/// forms: 1 (textbox "Username", textbox "Password", button "Login") | headings: 4`
pub fn structure(tree: &Tree) -> String {
    use std::collections::BTreeMap;
    let mut landmarks: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tables: Vec<usize> = Vec::new();
    let mut lists: Vec<usize> = Vec::new();
    let mut forms: Vec<String> = Vec::new();
    let mut headings = 0usize;
    for n in tree.root.walk() {
        match n.role.as_str() {
            "main" | "navigation" | "banner" | "contentinfo" | "search" | "complementary"
            | "region" | "article" | "dialog" | "alertdialog" => {
                *landmarks.entry(n.role.as_str()).or_default() += 1;
            }
            "table" | "grid" => tables.push(
                n.children.iter().filter(|c| c.role == "row").count()
                    + n.children
                        .iter()
                        .filter(|c| c.role == "rowgroup")
                        .map(|g| g.children.len())
                        .sum::<usize>(),
            ),
            "list" => lists.push(n.children.iter().filter(|c| c.role == "listitem").count()),
            "heading" => headings += 1,
            "form" => {
                let fields: Vec<String> = n
                    .walk()
                    .filter(|c| INTERACTIVE.contains(&c.role.as_str()))
                    .take(6)
                    .map(|c| format!("{} {}", c.role, webjit_core::quote(&c.name)))
                    .collect();
                forms.push(fields.join(", "));
            }
            _ => {}
        }
    }
    let mut parts = Vec::new();
    for dialog in tree
        .root
        .walk()
        .filter(|n| matches!(n.role.as_str(), "dialog" | "alertdialog"))
    {
        parts.push(format!(
            "{} {}",
            dialog.role,
            webjit_core::quote(&clip(&dialog.name, 120))
        ));
    }
    if !landmarks.is_empty() {
        parts.push(
            landmarks
                .iter()
                .map(|(k, v)| {
                    if *v > 1 {
                        format!("{k} x{v}")
                    } else {
                        k.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if !tables.is_empty() {
        parts.push(format!(
            "tables: {} ({} rows)",
            tables.len(),
            tables
                .iter()
                .map(|r| r.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !lists.is_empty() {
        parts.push(format!(
            "lists: {} ({} items)",
            lists.len(),
            lists
                .iter()
                .take(8)
                .map(|r| r.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !forms.is_empty() {
        parts.push(format!(
            "forms: {} ({})",
            forms.len(),
            forms
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ; ")
        ));
    }
    if headings > 0 {
        parts.push(format!("headings: {headings}"));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("structure: {}\n", parts.join(" | "))
    }
}

/// Render within `budget_tokens` (4 chars per token). Drops long static text first, then
/// folds runs of same-role siblings, then truncates with a count of omitted lines.
/// `interactive_only` keeps controls, headings and their ancestors.
pub fn compact(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> String {
    let text = compact_body(tree, budget_tokens.saturating_sub(45), interactive_only);
    let status = completeness(tree, Some(&text));
    let marker = if status["complete"] == true {
        "completeness=complete".to_owned()
    } else {
        format!(
            "completeness=partial reason={} continuation={}",
            status["reason"].as_str().unwrap_or("budget"),
            status["continuation"]["command"]
        )
    };
    format!("{text}\n{marker}")
}

/// Completeness is about the represented content, including folded/filtered nodes.
pub fn completeness(tree: &Tree, brief: Option<&str>) -> Value {
    let partial = tree.root.states.iter().any(|s| s == "partial");
    let omitted = brief.is_some_and(|text| {
        text.contains('…')
            || text.lines().any(|l| l.trim_start().starts_with("..."))
            || tree
                .root
                .walk()
                .filter(|n| !(n.role == "image" && n.name.is_empty()))
                .any(|n| {
                    !text
                        .lines()
                        .any(|l| l.trim_start().starts_with(&format!("e{} ", n.r#ref)))
                        || (!n.name.is_empty() && !text.contains(&webjit_core::quote(&n.name)))
                })
    });
    let reason = if tree.root.states.iter().any(|s| s == "pending_render") {
        Some("pending_render")
    } else if partial {
        Some("partial_tree")
    } else if omitted {
        Some("budget")
    } else {
        None
    };
    json!({"complete":reason.is_none(), "reason":reason,
        "continuation":reason.map(|_| json!({"command":["get","text"]}))})
}

fn compact_body(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> String {
    let budget = budget_tokens * 4;
    let mut keep: Option<HashSet<u64>> = None;
    if interactive_only {
        let mut set = HashSet::new();
        fn mark(n: &Node, path: &mut Vec<u64>, set: &mut HashSet<u64>) {
            path.push(n.r#ref);
            let is_hit =
                INTERACTIVE.contains(&n.role.as_str()) || n.role == "heading" || n.href.is_some();
            if is_hit {
                set.extend(path.iter().copied());
            }
            for c in &n.children {
                mark(c, path, set);
            }
            path.pop();
        }
        mark(&tree.root, &mut Vec::new(), &mut set);
        keep = Some(set);
    }
    let head = format!(
        "url {}\ntitle {}\n{}",
        clip(&tree.url, 100),
        webjit_core::quote(&clip(&tree.title, 120)),
        clip(&structure(tree), 600) + "\n"
    );
    for text_cap in [200usize, 80, 40, 0] {
        let mut lines = Vec::new();
        let mut emitted = HashSet::new();
        let mut dialog_used = 0;
        for role in ["dialog", "alertdialog", "main"] {
            for node in tree.root.walk().filter(|n| n.role == role) {
                if emitted.contains(&node.r#ref) {
                    continue;
                }
                let mut section = Vec::new();
                render(node, 0, text_cap, keep.as_ref(), &mut section, &emitted);
                let cap = if role == "main" {
                    usize::MAX
                } else {
                    (budget / 2).saturating_sub(dialog_used)
                };
                let mut used = 0;
                let mut omitted = 0;
                for line in section {
                    if used + line.len() < cap {
                        used += line.len() + 1;
                        lines.push(line);
                    } else {
                        omitted += 1;
                    }
                }
                if role != "main" {
                    dialog_used += used;
                }
                if omitted > 0 {
                    lines.push(format!(
                        "... {omitted} more {role} lines (use focus or full)"
                    ));
                }
                emitted.extend(node.walk().map(|n| n.r#ref));
            }
        }
        render(&tree.root, 0, text_cap, keep.as_ref(), &mut lines, &emitted);
        let body = lines.join("\n");
        if head.len() + body.len() <= budget || text_cap == 0 {
            if head.len() + body.len() <= budget {
                return head + &body;
            }
            let mut out = head.clone();
            let mut used = head.len();
            let mut shown = 0;
            for l in &lines {
                if used + l.len() + 40 > budget {
                    continue;
                }
                out.push_str(l);
                out.push('\n');
                used += l.len() + 1;
                shown += 1;
            }
            out.push_str(&format!(
                "... {} more lines (use focus or full)",
                lines.len() - shown
            ));
            return out;
        }
    }
    head
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}

fn render(
    n: &Node,
    depth: usize,
    text_cap: usize,
    keep: Option<&HashSet<u64>>,
    out: &mut Vec<String>,
    emitted: &HashSet<u64>,
) {
    if emitted.contains(&n.r#ref) {
        return;
    }
    if n.role == "image" && n.name.is_empty() {
        return;
    }
    if let Some(k) = keep {
        if !k.contains(&n.r#ref) {
            return;
        }
    }
    let mut node = n.clone();
    node.children.clear();
    if n.role == "text" {
        if text_cap == 0 {
            return;
        }
        if node.name.chars().count() > text_cap {
            node.name = node.name.chars().take(text_cap).collect::<String>() + "…";
        }
    }
    node.name = clip(&node.name, 120);
    node.href = node
        .href
        .filter(|h| !h.starts_with("data:"))
        .map(|h| clip(&h, 100));
    if INTERACTIVE.contains(&n.role.as_str()) {
        // State is evidence: budget labels/URLs/values, never clip the state suffix.
        node.value = node.value.map(|v| clip(&v, 80));
        node.href = node.href.map(|h| clip(&h, 60));
        out.push(format!("{}{}", "  ".repeat(depth.min(12)), node.line()));
    } else {
        out.push(clip(
            &format!("{}{}", "  ".repeat(depth.min(12)), node.line()),
            300,
        ));
    }
    // Facet groups can contain hundreds of values. Show the form's controls before
    // spending the remaining budget on expanded groups, so later facets stay discoverable.
    if text_cap < 200 && n.role == "form" {
        for group in [false, true] {
            for child in n.children.iter().filter(|c| (c.role == "group") == group) {
                render(child, depth + 1, text_cap, keep, out, emitted);
            }
        }
        return;
    }
    // Fold long runs of same-role siblings: keep the first eight, count the rest.
    let mut i = 0;
    while i < n.children.len() {
        let role = &n.children[i].role;
        let mut j = i;
        while j < n.children.len() && &n.children[j].role == role {
            j += 1;
        }
        let run = j - i;
        let popup = matches!(n.role.as_str(), "combobox" | "listbox" | "MenuListPopup");
        let limit = if (popup && role == "option" && run > 8) || (run > 12 && text_cap < 200) {
            8
        } else {
            run
        };
        for c in &n.children[i..i + limit] {
            render(c, depth + 1, text_cap, keep, out, emitted);
        }
        if limit < run {
            out.push(format!(
                "{}... {} more {}",
                "  ".repeat(depth + 1),
                run - limit,
                role
            ));
        }
        i = j;
    }
}

/// Line diff of two compact renders: `+` added, `-` removed, unchanged lines dropped.
pub fn diff(before: &str, after: &str) -> String {
    let a: HashSet<&str> = before.lines().collect();
    let b: HashSet<&str> = after.lines().collect();
    let mut out = Vec::new();
    for l in before.lines() {
        if !b.contains(l) {
            out.push(format!("- {}", l.trim_start()));
        }
    }
    for l in after.lines() {
        if !a.contains(l) {
            out.push(format!("+ {}", l.trim_start()));
        }
    }
    out.join("\n")
}

#[cfg(test)]
mod typed_controls {
    use super::*;
    #[test]
    fn false_and_mixed_control_states_survive_brief_lines() {
        let tree = tree_from_raw(&json!({"ax":{"nodes":[
            {"nodeId":"1","role":{"value":"RootWebArea"},"childIds":["2","3"]},
            {"nodeId":"2","backendDOMNodeId":2,"role":{"value":"checkbox"},"name":{"value":"Pink"},"properties":[{"name":"checked","value":{"value":"false"}},{"name":"disabled","value":{"value":false}}]},
            {"nodeId":"3","backendDOMNodeId":3,"role":{"value":"button"},"name":{"value":"Theatre"},"value":{"value":"all"},"properties":[{"name":"pressed","value":{"value":"mixed"}},{"name":"expanded","value":{"value":false}},{"name":"selected","value":{"value":true}}]}
        ]}})).unwrap();
        let brief = compact(&tree, 1500, false);
        assert!(
            brief.contains("checkbox \"Pink\" [checked=false, disabled=false]"),
            "{brief}"
        );
        let button = brief.lines().find(|l| l.contains("Theatre")).unwrap();
        for token in [
            "pressed=mixed",
            "expanded=false",
            "selected",
            "disabled=false",
            "= \"all\"",
        ] {
            assert!(button.contains(token), "{button}");
        }
    }
}
