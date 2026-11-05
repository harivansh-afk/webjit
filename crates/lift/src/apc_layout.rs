//! Convert DOMSnapshot's columnar attributes/layout into the metadata used by APC.
//! This supplies rendered naming information, never extra Tree nodes.
use serde_json::{json, Value};

pub(crate) fn document(snapshot: &Value) -> Value {
    let strings = &snapshot["strings"];
    fn string(strings: &Value, index: &Value) -> String {
        index
            .as_u64()
            .and_then(|i| strings.get(i as usize))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into()
    }
    fn doc(documents: &[Value], index: usize, strings: &Value, depth: usize) -> Value {
        if depth > 32 {
            return Value::Null;
        }
        let d = &documents[index];
        let n = &d["nodes"];
        let layout = &d["layout"];
        let count = n["nodeType"].as_array().map_or(0, Vec::len);
        let mut nodes: Vec<Value> = (0..count).map(|i| {
            json!({"backendNodeId":n["backendNodeId"][i],"nodeType":n["nodeType"][i],"nodeName":string(strings,&n["nodeName"][i]),"nodeValue":string(strings,&n["nodeValue"][i]),"attributes":n["attributes"][i].as_array().into_iter().flatten().map(|v|string(strings,v)).collect::<Vec<_>>(),"children":[],"rendered": "", "laidOut":false})
        }).collect();
        for (j, node) in layout["nodeIndex"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let Some(i) = node.as_u64().map(|n| n as usize).filter(|i| *i < count) else {
                continue;
            };
            nodes[i]["laidOut"] = json!(true);
            for (k, key) in ["display", "visibility", "content"].iter().enumerate() {
                nodes[i][key] = json!(string(strings, &layout["styles"][j][k]));
            }
            let text = string(strings, &layout["text"][j]);
            if !text.is_empty() {
                let mut rendered = nodes[i]["rendered"].as_str().unwrap_or_default().to_owned();
                rendered.push_str(&text);
                nodes[i]["rendered"] = json!(rendered);
            }
        }
        for (j, node) in n["contentDocumentIndex"]["index"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let (Some(i), Some(child)) = (
                node.as_u64(),
                n["contentDocumentIndex"]["value"][j].as_u64(),
            ) {
                if (i as usize) < count && (child as usize) < documents.len() {
                    nodes[i as usize]["contentDocument"] =
                        doc(documents, child as usize, strings, depth + 1);
                }
            }
        }
        // DOMSnapshot lists pseudo-elements next to their owner, not in render order:
        // `::before`/`::marker` precede the real children and `::after` follows them.
        let mut rank = vec![1u8; count];
        for (j, node) in n["pseudoType"]["index"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(i) = node.as_u64().map(|i| i as usize).filter(|i| *i < count) {
                rank[i] = match string(strings, &n["pseudoType"]["value"][j]).as_str() {
                    "before" | "marker" => 0,
                    "after" => 2,
                    _ => 1,
                };
            }
        }
        let mut children = vec![Vec::new(); count];
        for i in 0..count {
            if let Some(p) = n["parentIndex"][i]
                .as_u64()
                .map(|p| p as usize)
                .filter(|p| *p < count)
            {
                children[p].push(i);
            }
        }
        for c in &mut children {
            c.sort_by_key(|i| rank[*i]);
        }
        fn assemble(i: usize, nodes: &mut [Value], children: &[Vec<usize>]) -> Value {
            let cs: Vec<_> = children[i]
                .iter()
                .map(|c| assemble(*c, nodes, children))
                .collect();
            let mut node = nodes[i].take();
            node["children"] = json!(cs);
            node
        }
        if count == 0 {
            Value::Null
        } else {
            assemble(0, &mut nodes, &children)
        }
    }
    let documents = snapshot["documents"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    json!({"root": if documents.is_empty() { Value::Null } else { doc(documents,0,strings,0) }})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_negative_string_indices_and_css_text_alternatives() {
        // The ::after node is listed before the text child, as Chrome emits it.
        let raw = json!({"strings":["#document","A","#text","::after","See ","↗","inline","visible","\"↗\" / \"(external)\"","after"],"documents":[{
            "nodes":{"backendNodeId":[1,2,4,3],"nodeType":[9,1,1,3],"nodeName":[0,1,3,2],"nodeValue":[-1,-1,-1,4],"attributes":[[],[],[],[]],"parentIndex":[-1,0,1,1],"pseudoType":{"index":[2],"value":[9]}},
            "layout":{"nodeIndex":[1,2,3],"styles":[[6,7,-1],[6,7,8],[6,7,-1]],"text":[-1,5,4]}
        }]});
        let dom = document(&raw);
        assert_eq!(dom["root"]["nodeValue"], "");
        let mut node = webjit_core::Node {
            r#ref: 2,
            role: "link".into(),
            ..Default::default()
        };
        crate::apc_dom::enrich(&mut node, &dom);
        assert_eq!(node.name, "See (external)");
        assert!(node.children.is_empty(), "metadata must not add Tree nodes");
    }
}
