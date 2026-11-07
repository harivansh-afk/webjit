//! Bounded physical subtrees and frame scope.
use crate::{
    ax::{build_tree, MAX_DEPTH, MAX_NODES},
    completeness,
};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::HashSet;
use webjit_cdp::Page;
use webjit_core::{Node, Tree};
/// Raw CDP material for a fixture: `{url, title, ax: Accessibility.getFullAXTree result}`.
pub async fn raw_snapshot(page: &Page) -> Result<Value> {
    let (ax, meta) = ax_material(page).await?;
    let mut tree = build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )?;
    mark_frame_scope(page, &mut tree).await?;
    // Raw fixture AX material contains only the main frame. Do not certify
    // document scope when child frames are absent from that raw payload.
    match page.cmd("Page.getFrameTree", json!({})).await {
        Ok(frames)
            if frames["frameTree"]["frame"]["id"].is_string()
                && (frames["frameTree"]["childFrames"].is_null()
                    || frames["frameTree"]["childFrames"]
                        .as_array()
                        .is_some_and(Vec::is_empty)) => {}
        _ => mark_partial(&mut tree),
    }
    Ok(
        json!({"url": meta["url"], "title": meta["title"], "completeness":completeness(&tree,None), "ax": ax}),
    )
}

/// Build a tree from fixture material produced by [`raw_snapshot`].
pub fn tree_from_raw(raw: &Value) -> Result<Tree> {
    let mut tree = build_tree(
        &raw["ax"],
        raw["url"].as_str().unwrap_or_default(),
        raw["title"].as_str().unwrap_or_default(),
    )?;
    if raw["completeness"]["complete"] == false {
        mark_partial(&mut tree);
        if raw["completeness"]["reason"] == "cross-origin" {
            tree.root.states.push("cross-origin".into());
        }
    }
    Ok(tree)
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

async fn mark_frame_scope(page: &Page, tree: &mut Tree) -> Result<()> {
    let scope = page
        .eval(&format!(
            "({}).call(window)",
            include_str!("frame_scope.js")
        ))
        .await?;
    if scope["partial"] == true {
        mark_partial(tree);
    }
    if scope["crossOrigin"] == true {
        tree.root.states.push("cross-origin".into());
    }
    Ok(())
}

async fn append_frames(page: &Page, tree: &mut Tree) -> Result<()> {
    mark_frame_scope(page, tree).await?;
    let frames = match page.cmd("Page.getFrameTree", json!({})).await {
        Ok(frames) => frames,
        Err(_) => {
            mark_partial(tree);
            return Ok(());
        }
    };
    let origin = frames["frameTree"]["frame"]["securityOrigin"].as_str();
    let mut pending: Vec<_> = frames["frameTree"]["childFrames"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| (f, 1))
        .collect();
    let mut remaining = MAX_NODES.saturating_sub(tree.root.walk().count());
    let mut seen = HashSet::new();
    while let Some((frame, depth)) = pending.pop() {
        let Some(id) = frame["frame"]["id"].as_str() else {
            mark_partial(tree);
            continue;
        };
        if depth > 32 || seen.len() >= 64 || !seen.insert(id) || remaining == 0 {
            mark_partial(tree);
            continue;
        }
        // The DOM scope scan already accounted for visible inaccessible owners.
        // Do not address another renderer through this session's DOM domain.
        match (origin, frame["frame"]["securityOrigin"].as_str()) {
            (Some(parent), Some(child)) if parent != child => continue,
            (None, _) | (_, None) => {
                mark_partial(tree);
                continue;
            }
            _ => {}
        }
        // An owner may detach or become inaccessible between these commands.
        // Keep the readable document, but never certify the omitted frame.
        let child = async {
            let owner = page.cmd("DOM.getFrameOwner", json!({"frameId":id})).await?;
            let backend = owner["backendNodeId"].as_u64().context("frame owner identity missing")?;
            let object = page.cmd("DOM.resolveNode", json!({"backendNodeId":backend})).await?;
            let oid = object["object"]["objectId"].as_str().context("frame owner detached")?;
            let visible = page.cmd("Runtime.callFunctionOn", json!({"objectId":oid,"returnByValue":true,
                "functionDeclaration":"function(){return this.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !this.closest('[aria-hidden=true],[inert]')}"})).await;
            let _ = page.cmd("Runtime.releaseObject", json!({"objectId":oid})).await;
            let visible = visible?;
            anyhow::ensure!(visible.get("exceptionDetails").is_none(), "frame visibility unavailable");
            if visible["result"]["value"] == false { return Ok(None); }
            anyhow::ensure!(visible["result"]["value"] == true, "frame visibility unavailable");
            anyhow::ensure!(origin.is_some() && frame["frame"]["securityOrigin"].as_str() == origin, "inaccessible frame");
            let ax = page.cmd("Accessibility.getFullAXTree", json!({"frameId":id})).await?;
            let child = build_tree(&ax, &tree.url, "")?;
            Ok::<_, anyhow::Error>(Some((backend,child)))
        }.await;
        match child {
            Ok(Some((owner, child))) => {
                let count = child.root.walk().count();
                if count > remaining {
                    mark_partial(tree);
                    continue;
                }
                remaining -= count;
                if child.root.states.iter().any(|s| s == "partial") {
                    mark_partial(tree);
                }
                fn attach(
                    node: &mut Node,
                    owner: u64,
                    child: &mut Option<Node>,
                    depth: usize,
                    partial: &mut bool,
                ) -> bool {
                    if depth >= MAX_DEPTH {
                        return false;
                    }
                    if node.r#ref == owner {
                        let mut child = child.take().unwrap();
                        fn trim(node: &mut Node, depth: usize, partial: &mut bool) {
                            if depth <= 1 {
                                if !node.children.is_empty() {
                                    node.children.clear();
                                    *partial = true;
                                }
                            } else {
                                for c in &mut node.children {
                                    trim(c, depth - 1, partial);
                                }
                            }
                        }
                        trim(&mut child, MAX_DEPTH - depth - 1, partial);
                        node.children.push(child);
                        return true;
                    }
                    node.children
                        .iter_mut()
                        .any(|n| attach(n, owner, child, depth + 1, partial))
                }
                let mut child = Some(child.root);
                let mut truncated = false;
                if !attach(&mut tree.root, owner, &mut child, 0, &mut truncated) {
                    tree.root.children.push(child.unwrap());
                }
                if truncated {
                    mark_partial(tree);
                }
                pending.extend(
                    frame["childFrames"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|f| (f, depth + 1)),
                );
            }
            Ok(None) => {}
            Err(_) => mark_partial(tree),
        }
    }
    Ok(())
}

fn mark_partial(tree: &mut Tree) {
    if !tree.root.states.iter().any(|s| s == "partial") {
        tree.root.states.push("partial".into());
    }
}

async fn ax_material(page: &Page) -> Result<(Value, Value)> {
    // Measure before AX work, which can stall Chrome on very large documents.
    let meta = page
        .eval(r#"({url: location.href, title: document.title, elements: document.querySelectorAll('*').length,
            empty: location.href === 'about:blank' && document.readyState === 'complete' &&
                !document.styleSheets.length && !document.adoptedStyleSheets.length &&
                document.documentElement?.childNodes.length === 2 &&
                document.head?.childNodes.length === 0 && document.body?.childNodes.length === 0 &&
                !document.documentElement.attributes.length && !document.head.attributes.length && !document.body.attributes.length &&
                !document.documentElement.shadowRoot && !document.head.shadowRoot && !document.body.shadowRoot})"#)
        .await
        .unwrap_or(Value::Null);
    // The pre-navigation graph observation commonly sees a pristine blank tab.
    // Initializing AX there keeps Chrome's full cache active while the next
    // document loads, defeating the bounded path for a very large destination.
    // A script-populated about:blank still takes the ordinary semantic AX path.
    if meta["empty"] == true || meta["elements"].as_u64().unwrap_or_default() > 20_000 {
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
        subtree_ax(page, backend),
        page.eval("({url:location.href,title:document.title})"),
    )?;
    subtree_from_ax(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
        backend,
    )
}

// Synchronous per-node commands: `queryAXTree` waits for a document-wide
// accessibility update, which costs ~165 ms on a Wikipedia article whatever
// the subtree size. Breadth-first `getChildAXNodes` costs one round trip per
// tree level, children of a level fetched concurrently.
async fn subtree_ax(page: &Page, backend: u64) -> Result<Value> {
    if page.enable_accessibility().await? {
        // The renderer builds the tree in its next rendering lifecycle; node
        // children read before that are empty or stale. Two frames bracket
        // one lifecycle; a throttled tab proceeds after the cap (then the
        // per-node fallback below computes nodes on demand).
        let _ = page
            .eval(
                "new Promise(resolve => { const cap = setTimeout(() => resolve(false), 1000); \
                 requestAnimationFrame(() => requestAnimationFrame(() => { clearTimeout(cap); resolve(true); })); })",
            )
            .await;
    }
    let root = page
        .cmd(
            "Accessibility.getPartialAXTree",
            json!({"backendNodeId":backend,"fetchRelatives":false}),
        )
        .await?;
    let root = root["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|n| n["backendDOMNodeId"] == backend)
        .cloned();
    let child_ids = |node: &Value| -> Vec<String> {
        node["childIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_owned))
            .collect()
    };
    let is_frame = |node: &Value| {
        node["role"]["value"]
            .as_str()
            .is_some_and(|r| r.starts_with("Iframe"))
    };
    // `getChildAXNodes(id)` returns the children of `id`: the frontier holds
    // parents whose children are still unread.
    let levels = async {
        let root = root.context("selected node has no accessibility node")?;
        let parents = |node: &Value| -> Option<String> {
            (!child_ids(node).is_empty()).then(|| node["nodeId"].as_str().map(str::to_owned))?
        };
        let mut frontier: Vec<String> = parents(&root).into_iter().collect();
        let mut seen: HashSet<String> = frontier.iter().cloned().collect();
        let mut nodes = vec![root];
        while !frontier.is_empty() && nodes.len() < MAX_NODES {
            if nodes.iter().any(is_frame) {
                anyhow::bail!("frame boundary");
            }
            let mut next = Vec::new();
            for batch in frontier.chunks(64) {
                let mut tasks = tokio::task::JoinSet::new();
                for id in batch {
                    let (page, id) = (page.clone(), id.clone());
                    tasks.spawn(async move {
                        page.cmd("Accessibility.getChildAXNodes", json!({"id":id}))
                            .await
                    });
                }
                while let Some(reply) = tasks.join_next().await {
                    let reply = reply??;
                    let children = reply["nodes"]
                        .as_array()
                        .context("child AX nodes missing")?;
                    // A reply may repeat nodes already collected; each node
                    // is kept and expanded once.
                    for child in children {
                        let Some(id) = child["nodeId"].as_str() else {
                            anyhow::bail!("child AX node without identity");
                        };
                        if !seen.insert(id.to_owned()) {
                            continue;
                        }
                        next.extend(parents(child));
                        nodes.push(child.clone());
                    }
                }
            }
            frontier = next;
        }
        // Children reported for a node the renderer has not finished (a
        // stale cache) point at nodes it never returned.
        let ids: HashSet<&str> = nodes.iter().filter_map(|n| n["nodeId"].as_str()).collect();
        if nodes.len() < MAX_NODES
            && nodes
                .iter()
                .flat_map(child_ids)
                .any(|id| !ids.contains(id.as_str()))
        {
            anyhow::bail!("stale accessibility children");
        }
        // Dangling child ids past the node budget mark the tree partial.
        Ok::<_, anyhow::Error>(json!({"nodes":nodes}))
    }
    .await;
    // Nodes without accessibility objects and frame boundaries keep the
    // established physical-subtree fallback. It includes accessible frames
    // and marks inaccessible content incomplete.
    match levels {
        Ok(ax) => Ok(ax),
        Err(_) => bounded_ax(page, Some(backend), MAX_NODES).await,
    }
}

/// Resolve role/name selectors using computed AX labels without transferring
/// the document tree. Keep the core resolver's normalization and matching tiers.
/// `None` means the caller must resolve on the document overview as before:
/// name-only selectors (a role filter is what keeps the query small) and
/// pages with child frames, whose nodes the overview would also consider.
pub async fn resolve_target(page: &Page, target: &webjit_core::Target) -> Result<Option<u64>> {
    // A structural path walks the document tree; a flat role query cannot.
    if !target.path.is_empty() {
        return Ok(None);
    }
    let role = match target.role.as_str() {
        "" => return Ok(None),
        "document" => "RootWebArea",
        "text" => "StaticText",
        role => role,
    };
    page.enable_accessibility().await?;
    let document = page.cmd("DOM.getDocument", json!({"depth":0})).await?;
    let reply = page
        .cmd(
            "Accessibility.queryAXTree",
            json!({"nodeId":document["root"]["nodeId"],"role":role}),
        )
        .await?;
    let mut candidates = reply["nodes"]
        .as_array()
        .context("target AX nodes missing; retry the target lookup")?
        .clone();
    let want = webjit_core::normalize(&target.name);
    if !want.is_empty()
        && !candidates.iter().any(|n| {
            webjit_core::normalize(n["name"]["value"].as_str().unwrap_or_default()) == want
        })
    {
        let mut compatible = Vec::new();
        for other in [
            "heading",
            "textbox",
            "searchbox",
            "combobox",
            "button",
            "link",
        ] {
            if other == role || !webjit_core::compatible_role(role, other) {
                continue;
            }
            let reply = page
                .cmd(
                    "Accessibility.queryAXTree",
                    json!({"nodeId":document["root"]["nodeId"],"role":other}),
                )
                .await?;
            compatible.extend(
                reply["nodes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|n| {
                        webjit_core::normalize(n["name"]["value"].as_str().unwrap_or_default())
                            == want
                    })
                    .cloned(),
            );
        }
        // Multiple alternate roles require a common document-order index; use
        // the bounded overview resolver rather than inventing an order here.
        if compatible.len() > 1 {
            return Ok(None);
        }
        candidates.extend(compatible);
    }
    if candidates.is_empty() || candidates.len() > MAX_NODES {
        return Ok(None);
    }
    let children: Vec<Value> = candidates
        .iter_mut()
        .map(|n| {
            n["childIds"] = json!([]);
            n["nodeId"].clone()
        })
        .collect();
    candidates.insert(
        0,
        json!({"nodeId":"read-targets","role":{"value":"RootWebArea"},"childIds":children}),
    );
    let tree = build_tree(&json!({"nodes":candidates}), "", "")?;
    let Some(backend) = webjit_core::resolve(&tree, target)
        .ok()
        .map(|n| n.r#ref)
        .filter(|id| *id > 0 && *id < webjit_core::SYNTHETIC_REF)
    else {
        return Ok(None);
    };
    // The overview resolver also sees accessible child frames in document
    // order. Only a frameless document resolves identically here.
    let frames = page.cmd("Page.getFrameTree", json!({})).await?;
    let frameless = frames["frameTree"]["frame"]["id"].is_string()
        && frames["frameTree"]["childFrames"]
            .as_array()
            .is_none_or(Vec::is_empty);
    Ok(frameless.then_some(backend))
}

pub(crate) fn subtree_from_ax(ax: &Value, url: &str, title: &str, backend: u64) -> Result<Tree> {
    let mut tree = build_tree(ax, url, title)?;
    let cross_origin = ax["crossOrigin"] == true;
    let partial = ax["partial"] == true || tree.root.states.iter().any(|s| s == "partial");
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
            states: if partial {
                vec!["partial".into()]
            } else {
                vec![]
            },
            children,
            ..Default::default()
        };
    }
    if cross_origin {
        tree.root.states.push("cross-origin".into());
    }
    Ok(tree)
}

// Huge overviews contain only visible DOM text, avoiding even global AX cache
// initialization. Selected subtrees get exact AX semantics; controls are never
// guessed from tags. Both paths retain real backend refs and a bounded skeleton.
async fn bounded_ax(page: &Page, backend: Option<u64>, budget: usize) -> Result<Value> {
    let budget = budget.min(MAX_NODES);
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
        const nodes = [], parents = [], pending = [{{node:root,parent:-1,depth:0}}];
        let inaccessible = false, crossOrigin = false;
        while(pending.length && nodes.length < {budget}) {{
          const {{node:n,parent,depth}} = pending.pop();
          if(depth >= 96) {{ inaccessible = true; continue; }}
          if(n.nodeType === 1 && /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE)$/.test(n.tagName)) continue;
          if(n.nodeType === 3 && !n.textContent.trim()) continue;
          const index = nodes.length;
          nodes.push(n); parents.push(parent);
          const children = n.shadowRoot ? n.shadowRoot.childNodes : n.childNodes;
          if(n.tagName === 'IFRAME' || n.tagName === 'FRAME') {{
            try {{ if(n.contentDocument && pending.length + nodes.length < {budget}) pending.push({{node:n.contentDocument,parent:index,depth:depth+1}}); else {{ inaccessible = true; crossOrigin ||= !n.contentDocument; }} }}
            catch(_) {{ inaccessible = true; crossOrigin = true; }}
          }}
          for(let i=children.length-1;i>=0;i--) {{
            if(pending.length + nodes.length >= {budget}) {{ inaccessible = true; continue; }}
            pending.push({{node:children[i],parent:index,depth:depth+1}});
          }}
        }}
        nodes.crossOrigin = crossOrigin; nodes.parents = parents; nodes.partial = pending.length > 0 || inaccessible;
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
            page.cmd("Runtime.callFunctionOn",json!({"objectId":oid,"functionDeclaration":r#"function(){return {parents:this.parents,partial:this.partial,crossOrigin:this.crossOrigin,title:document.title,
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
        anyhow::ensure!(parents.len() <= MAX_NODES, "DOM traversal exceeded node budget; select a smaller subtree");
        let mut partial = metadata["result"]["value"]["partial"] == true;
        objects.retain(|(index,_)| { let valid = *index < parents.len(); partial |= !valid; valid });
        let mut nodes = vec![Value::Null; parents.len()];
        let mut copied=0usize;
        let mut exhausted=false;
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
                    if let Some(size)=material_size(node, (64*1024*1024usize).saturating_sub(copied)).filter(|_|node.is_object()) {
                        copied+=size;nodes[index]=node.clone();
                    }else{partial=true;exhausted=true;}
                }
            }
            if exhausted {break;}
        }
        // DOM ancestry provides the bounded skeleton. Only selected subtrees
        // carry semantic controls; overviews expose literal visible text.
        // Missing/ignored DOM nodes must retain children so they can be spliced.
        partial |= link_dom_parents(&mut nodes, parents);
        Ok(json!({"nodes":nodes,"partial":partial,"crossOrigin":metadata["result"]["value"]["crossOrigin"]}))
    }.await;
    let _ = page
        .cmd("Runtime.releaseObjectGroup", json!({"objectGroup":group}))
        .await;
    result
}

// Check before cloning per-node replies: node count alone does not bound names,
// properties or unexpected peer metadata accumulated across CDP batches.
pub(crate) fn material_size(value: &Value, limit: usize) -> Option<usize> {
    fn visit(value: &Value, left: &mut usize) -> Option<()> {
        *left = left.checked_sub(std::mem::size_of::<Value>())?;
        match value {
            Value::String(s) => {
                *left = left.checked_sub(s.len())?;
            }
            Value::Array(a) => {
                for value in a {
                    visit(value, left)?;
                }
            }
            Value::Object(o) => {
                for (key, value) in o {
                    *left = left.checked_sub(key.len().saturating_add(64))?;
                    visit(value, left)?;
                }
            }
            _ => {}
        }
        Some(())
    }
    let mut left = limit;
    visit(value, &mut left)?;
    Some(limit - left)
}

// DOM parents are peer input: only a previous index can be an ancestor.
pub(crate) fn link_dom_parents(nodes: &mut [Value], parents: &[Value]) -> bool {
    let mut partial = nodes.len() != parents.len();
    for (i, node) in nodes.iter_mut().enumerate() {
        if !node.is_object() {
            partial |= !node.is_null();
            *node = json!({"ignored":true});
        }
        node["nodeId"] = json!(i.to_string());
        node["childIds"] = json!([]);
    }
    for (i, parent) in parents.iter().enumerate().take(nodes.len()) {
        match parent.as_i64() {
            Some(-1) if i == 0 => {}
            Some(p) if p >= 0 && (p as usize) < i => {
                if let Some(children) = nodes[p as usize]["childIds"].as_array_mut() {
                    children.push(json!(i.to_string()));
                } else {
                    partial = true;
                }
            }
            _ => partial = true,
        }
    }
    partial
}
