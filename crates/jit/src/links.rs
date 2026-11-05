use crate::{array, ssr, string, truth};
use anyhow::{bail, ensure, Result};
use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashSet;
use url::Url;
pub fn document_goal(goal: &str) -> bool {
    crate::regex(r"(?i)\b(open|download|view|read)\b")
        .unwrap()
        .is_match(goal)
        && crate::regex(r"(?i)\b(document|pdf|form|report|guide|article|paper|manual)\b")
            .unwrap()
            .is_match(goal)
}
pub fn quote(v: &Value) -> String {
    let s = v
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string());
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
pub fn ranked_links(
    rows: &Value,
    goal: &str,
    base: &str,
    allowed: &HashSet<String>,
    limit: usize,
) -> Vec<Value> {
    let text = crate::regex(r"https?://\S+")
        .unwrap()
        .replace_all(goal, "")
        .to_lowercase();
    let mut terms = crate::regex(r"[a-z0-9]+")
        .unwrap()
        .find_iter(&text)
        .map(|m| m.as_str().to_owned())
        .collect::<HashSet<_>>();
    for s in "go to and the a an of from for on in with find show browse open view read download page document first me that this is are can you get".split_whitespace(){terms.remove(s);}
    let Ok(base) = Url::parse(base) else {
        return vec![];
    };
    fn walk(
        v: &Value,
        base: &Url,
        allowed: &HashSet<String>,
        terms: &HashSet<String>,
        document: bool,
        out: &mut Vec<Value>,
    ) {
        if let Some(o) = v.as_object() {
            for key in ["href", "url", "link"] {
                let Some(raw) = v[key].as_str() else { continue };
                let Ok(u) = base.join(raw) else { continue };
                if !matches!(u.scheme(), "http" | "https")
                    || !u.username().is_empty()
                    || u.password().is_some()
                    || !allowed.contains(&u.origin().ascii_serialization())
                    || crate::regex(r"(?i)/(logout|signout|delete|remove|checkout|cart)(?:[/?.]|$)")
                        .unwrap()
                        .is_match(u.path())
                {
                    continue;
                }
                let text = ["text", "title", "name", "description"]
                    .iter()
                    .map(|k| string(&v[k]))
                    .collect::<Vec<_>>()
                    .join(" ");
                let raw = percent_encoding::percent_decode_str(&format!("{u} {text}"))
                    .decode_utf8_lossy()
                    .to_lowercase();
                let words = crate::regex(r"[a-z0-9]+")
                    .unwrap()
                    .find_iter(&raw)
                    .map(|m| m.as_str())
                    .collect::<HashSet<_>>();
                let score = terms.iter().filter(|t| words.contains(t.as_str())).count()
                    + if document && u.path().to_lowercase().ends_with(".pdf") {
                        2
                    } else {
                        0
                    };
                if score > 0 {
                    out.push(json!({"url":u.as_str(),"text":text,"score":score}));
                }
            }
            for v in o.values() {
                walk(v, base, allowed, terms, document, out)
            }
        } else {
            for v in array(v) {
                walk(v, base, allowed, terms, document, out)
            }
        }
    }
    let mut out = vec![];
    walk(rows, &base, allowed, &terms, document_goal(goal), &mut out);
    out.sort_by_key(|v| std::cmp::Reverse(v["score"].as_u64().unwrap_or(0)));
    let mut seen = HashSet::new();
    out.retain(|v| seen.insert(string(&v["url"]).to_owned()));
    out.truncate(limit);
    out
}
pub fn fetch_expression(url: &str) -> String {
    r#"(async () => {
const r=await fetch(URL,{method:'GET',credentials:'include',redirect:'error',signal:AbortSignal.timeout(2500)});
if(!r.ok)throw Error('document HTTP '+r.status);
const reader=r.body.getReader();let chunks=[],size=0;
while(true){const v=await reader.read();if(v.done)break;size+=v.value.length;if(size>4194304){await reader.cancel();throw Error('document exceeds 4 MiB');}chunks.push(v.value);}
let binary='';for(const c of chunks)for(let i=0;i<c.length;i+=8192)binary+=String.fromCharCode(...c.subarray(i,i+8192));
return {url:r.url,mime:r.headers.get('content-type')||'',base64:btoa(binary)};
})()"#.replace("URL",&json!(url).to_string())
}
pub fn lift_document(response: &Value) -> Result<Value> {
    let data = base64::engine::general_purpose::STANDARD.decode(string(&response["base64"]))?;
    ensure!(data.len() <= 4 * 1024 * 1024, "document exceeds 4 MiB");
    let content = if data.starts_with(b"%PDF-") {
        let pdf = lopdf::Document::load_mem(&data)?;
        let pages = pdf.get_pages();
        let blocks = pages
            .keys()
            .take(50)
            .map(|p| pdf.extract_text(&[*p]).unwrap_or_default())
            .collect::<Vec<_>>();
        json!({"text_blocks":blocks,"pages":pages.len()})
    } else if string(&response["mime"]).to_lowercase().contains("html") {
        ssr::lift_html(&String::from_utf8_lossy(&data), string(&response["url"]))?
    } else {
        bail!("document is neither PDF nor HTML")
    };
    ensure!(
        array(&content["text_blocks"])
            .iter()
            .any(|t| !string(t).trim().is_empty())
            || truth(&content["tables"]),
        "document has no readable content"
    );
    Ok(json!({"fetched_document":response["url"],"content":content}))
}
