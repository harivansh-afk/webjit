//! Stored calls run in the caller's authority, tab, deadline and cumulative budget.
use super::*;
use monty_types::{CallArgs, MontyObject};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub enum FunctionBody {
    Program {
        source: String,
        proof: BTreeMap<String, String>,
    },
    Endpoint {
        endpoint: Value,
        args: BTreeMap<String, Value>,
        tier: Option<String>,
    },
    Provider {
        expression: String,
        schema: Value,
    },
}
pub struct FunctionPlan {
    pub id: String,
    pub name: String,
    pub writes: Vec<crate::WriteKind>,
    pub body: FunctionBody,
}
/// CLI owns descriptors/storage, avoiding a program -> functions -> program cycle.
/// Both run and Python site methods use this exact dispatch boundary.
pub trait FunctionLibrary: Send + Sync {
    fn prelude(&self, url: &str, task: &str) -> Result<String, String>;
    fn search(&self, url: &str, task: &str, query: &str, k: usize) -> Result<Value, String>;
    fn resolve(
        &self,
        url: &str,
        task: &str,
        name: &str,
        args: &BTreeMap<String, Value>,
    ) -> Result<FunctionPlan, String>;
    fn record(&self, url: &str, id: &str, success: bool, tier: Option<&str>) -> Result<(), String>;
}
#[derive(Default)]
pub(super) struct FunctionState {
    pub library: Option<Arc<dyn FunctionLibrary>>,
    pub depth: usize,
    pub deadline: Option<Instant>,
}
impl Executor {
    pub fn with_functions(mut self, library: Arc<dyn FunctionLibrary>) -> Self {
        self.functions.library = Some(library);
        self
    }
    pub(super) async fn function_host(
        &mut self,
        name: &str,
        args: &CallArgs,
    ) -> Result<MontyObject, String> {
        let library = self
            .functions
            .library
            .clone()
            .ok_or("functions unavailable; use the webjit CLI or MCP runtime")?;
        let current = self.env(self.surface.clone().url()).await?;
        let name_arg = args
            .arg(0)
            .or_else(|| {
                args.kwarg(if name == "_functions_search" {
                    "query"
                } else {
                    "id"
                })
            })
            .and_then(|v| v.as_str().map(str::to_owned))
            .ok_or("function name/query must be a string")?;
        if name == "_functions_search" {
            let k = args
                .arg(1)
                .or_else(|| args.kwarg("k"))
                .map(|v| v.as_int().ok_or("k must be an integer"))
                .transpose()?
                .unwrap_or(8)
                .clamp(1, 5000) as usize;
            let value = library.search(&current, &self.task, &name_arg, k)?;
            return self.host_json(&value);
        }
        let params = args
            .arg(1)
            .or_else(|| args.kwarg("args"))
            .map(|v| super::python::values::object_json(v, 0))
            .transpose()?
            .unwrap_or_else(|| json!({}));
        let params: BTreeMap<String, Value> =
            serde_json::from_value(params).map_err(|_| "function params must be an object")?;
        if self.functions.depth >= 8 {
            return Err("function nesting exceeds eight calls; use a non-recursive program".into());
        }
        let plan = library
            .resolve(&current, &self.task, &name_arg, &params)
            .map_err(|error| {
                self.writes.failed = Some(format!("function contract rejected: {error}"));
                error
            })?;
        self.function_events
            .push(json!({"id":plan.id,"name":plan.name,"success":false}));
        let event_index = self.function_events.len() - 1;
        let result = match &plan.body {
            FunctionBody::Program { source, proof } => {
                let http = plan
                    .writes
                    .iter()
                    .all(|k| *k == crate::WriteKind::Navigate)
                    .then(|| crate::http_replay::plan(source))
                    .flatten();
                let http_surface = http
                    .as_ref()
                    .and_then(|p| self.surface.http_replay_surface(&p.url));
                let tier = if http_surface.is_some() {
                    "http"
                } else {
                    "program"
                };
                let previous = http_surface.map(|s| std::mem::replace(&mut self.surface, s));
                let result = self
                    .function_program(
                        if previous.is_some() {
                            &http.as_ref().unwrap().source
                        } else {
                            source
                        },
                        proof,
                    )
                    .await;
                if let Some(surface) = previous {
                    self.surface = surface;
                    self.tree = None;
                }
                result.map(|v| (v, tier))
            }
            FunctionBody::Endpoint {
                endpoint,
                args,
                tier,
            } => {
                self.function_endpoint(endpoint, args, tier.as_deref())
                    .await
            }
            FunctionBody::Provider { expression, schema } => {
                async {
                    let value = self.env(self.surface.clone().js(expression)).await?;
                    self.host_budget.json(&value)?;
                    let rows = value.as_array().cloned().unwrap_or_else(|| vec![value]);
                    for row in &rows {
                        crate::sdk::validate(row, schema, "$")?;
                    }
                    Ok((json!(rows), "page"))
                }
                .await
            }
        };
        self.function_events[event_index]["success"] = json!(result.is_ok());
        let tier = result.as_ref().ok().map(|(_, tier)| *tier);
        self.function_events[event_index]["tier"] = json!(tier);
        // Storage cannot turn a completed write into an invitation to resend.
        if let Err(error) = library.record(&current, &plan.id, result.is_ok(), tier) {
            self.sdk_warnings.push(error);
        }
        match result {
            Ok((value, _)) => {
                self.host_budget.json(&value)?;
                let text = crate::grounding::text(&value);
                self.record_observation("function", &plan.name, &text, None);
                self.evidence.push(text);
                self.host_json(&value)
            }
            Err(error) => {
                // Caught failures must not erase a failed nested contract/grounding check.
                self.writes.failed = Some(format!(
                    "function {} failed: {error}; inspect the live page and repair the program",
                    plan.name
                ));
                Err(self.writes.failed.clone().unwrap())
            }
        }
    }
    async fn function_program(
        &mut self,
        source: &str,
        proof: &BTreeMap<String, String>,
    ) -> Result<Value, String> {
        if !write_contract::replay_eligible(proof) {
            return Err("stored program lacks current runtime proof; run a fresh program".into());
        }
        let expected: Vec<Value> = proof
            .keys()
            .find_map(|k| k.strip_prefix(write_contract::KEY))
            .map(serde_json::from_str)
            .transpose()
            .map_err(|_| "invalid stored effect contract; repair the function")?
            .unwrap_or_default();
        if let Some(parent) = &self.writes.expected {
            let start = self.writes.reports.len();
            if parent.get(start..start + expected.len()) != Some(expected.as_slice()) {
                return Err("nested function differs from the parent write contract; inspect the page before dispatch".into());
            }
        }
        let mut action_outcomes = std::mem::take(&mut self.action_outcomes);
        let mut evidence_log = std::mem::take(&mut self.evidence_log);
        let evidence = std::mem::take(&mut self.evidence);
        let fetch_bodies = std::mem::take(&mut self.fetch_bodies);
        let guards = std::mem::take(&mut self.guards);
        let parent_proof = self.proof_summary.take();
        let unverified = std::mem::take(&mut self.unverified);
        let navigation = self.first_navigation.take();
        let responses = std::mem::take(&mut self.sdk_responses);
        let repaired_targets = std::mem::take(&mut self.repaired_targets);
        let canon = std::mem::take(&mut self.canon);
        let queried_css = std::mem::take(&mut self.queried_css);
        let line_targets = std::mem::take(&mut self.line_targets);
        let data_reads = std::mem::take(&mut self.data_reads);
        let used_data = std::mem::take(&mut self.used_data);
        let save = self.save.take();
        let call_position = self.call_position;
        self.tree = None;
        let parent_expected = self.writes.expected.take();
        let parent_reports = std::mem::take(&mut self.writes.reports);
        let parent_js_read_only = self.writes.js_read_only;
        self.writes.expected = Some(expected);
        self.writes.js_read_only = proof
            .get(write_contract::JS_READ_KEY)
            .is_some_and(|kind| kind == "guard");
        self.functions.depth += 1;
        let outcome = Box::pin(self.run_python(source)).await;
        self.functions.depth -= 1;
        action_outcomes.append(&mut self.action_outcomes);
        self.action_outcomes = action_outcomes;
        evidence_log.append(&mut self.evidence_log);
        self.evidence_log = evidence_log;
        self.writes.expected = parent_expected;
        self.writes.js_read_only = parent_js_read_only;
        let mut child_reports = std::mem::take(&mut self.writes.reports);
        self.writes.reports = parent_reports;
        self.writes.reports.append(&mut child_reports);
        self.effects.extend(outcome.effects);
        let accepted = outcome.status == Status::Done && self.proof_summary.is_some();
        let failure = if outcome.reason.is_empty() {
            format!("unverified: {}", self.unverified.join(", "))
        } else {
            outcome.reason
        };
        self.evidence.extend(evidence);
        self.fetch_bodies.extend(fetch_bodies);
        self.guards.extend(guards);
        self.proof_summary = parent_proof;
        self.unverified = unverified;
        self.first_navigation = navigation.or_else(|| self.first_navigation.take());
        self.sdk_responses.extend(responses);
        self.repaired_targets = repaired_targets;
        self.canon.extend(canon);
        self.queried_css.extend(queried_css);
        self.line_targets.extend(line_targets);
        self.call_position = call_position;
        self.data_reads = data_reads;
        self.used_data.extend(used_data);
        self.save = save;
        if !accepted {
            return Err(failure);
        }
        Ok(serde_json::from_str(&outcome.answer).unwrap_or_else(|_| json!(outcome.answer)))
    }
    async fn function_endpoint(
        &mut self,
        endpoint: &Value,
        args: &BTreeMap<String, Value>,
        preferred: Option<&str>,
    ) -> Result<(Value, &'static str), String> {
        let (url, method, body) = crate::sdk::request(endpoint, args)?;
        let sdk = crate::sdk::Sdk {
            source: String::new(),
            endpoints: vec![endpoint.clone()],
        };
        let id = endpoint["id"]
            .as_str()
            .ok_or("endpoint lacks id; recompile its recording")?;
        sdk.authorize(id, &url, &method)?;
        sdk.authorize_body(id, &body)?;
        // Published endpoints are read-only. Mutations must have a proven program contract.
        if crate::sdk_fetch::is_write(&url, &method, &body) {
            return Err("endpoint has unproven writes; run a fresh authorized program".into());
        }
        let (mut headers, base_options) = sdk.replay_options(id, &url)?;
        if !body.is_null() && headers.get("content-type").is_none() {
            headers["content-type"] = json!("application/json");
        }
        let tiers: &[&str] = if preferred == Some("page") {
            &["page"]
        } else {
            &["process", "page"]
        };
        let mut last = String::new();
        for tier in tiers {
            let mut options = base_options.clone();
            options["function_tier"] = json!(tier);
            options["allow_write"] = json!(false);
            let response = self
                .env(self.surface.clone().sdk_fetch(
                    &url,
                    &method,
                    body.clone(),
                    headers.clone(),
                    options,
                ))
                .await;
            let result = async {
                let response = response?;
                self.host_budget.json(&response)?;
                crate::sdk::complete_response(&response)?;
                let status = response["status"].as_u64().unwrap_or(0);
                if !(200..300).contains(&status) {
                    return Err(format!(
                        "function HTTP {status}; inspect the page or sign in"
                    ));
                }
                let mut value = response["body"].clone();
                if endpoint["response_format"] == "html-lift" {
                    let html = value
                        .as_str()
                        .ok_or("HTML endpoint did not return text; inspect the page")?;
                    let expression = format!(
                        "({})({}, {})",
                        include_str!("lift_html.js"),
                        json!(html),
                        json!(url)
                    );
                    value = self.env(self.surface.clone().js(&expression)).await?;
                    self.host_budget.json(&value)?;
                }
                crate::sdk::validate(&value, &endpoint["response_schema"], "$")?;
                if value["errors"].as_array().is_some_and(|a| !a.is_empty()) {
                    return Err("function GraphQL errors; inspect the page".into());
                }
                crate::sdk::rows(endpoint, &value)
            }
            .await;
            match result {
                Ok(rows) => {
                    self.data_reads
                        .push((self.call_position, url.clone(), false));
                    return Ok((rows, if *tier == "page" { "page" } else { "process" }));
                }
                Err(error) => last = error,
            }
        }
        Err(format!(
            "function tiers exhausted: {last}; inspect the page and save a fresh function"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    #[derive(Default)]
    struct Html {
        fetched: AtomicUsize,
        lifted: AtomicUsize,
    }
    #[async_trait::async_trait]
    impl Surface for Html {
        async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
            Ok(self.tree().await?.render())
        }
        async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
            panic!("endpoint reads must not navigate")
        }
        async fn click(&self, _: webjit_core::Ref) -> Result<webjit_core::Effect, SurfaceError> {
            panic!("endpoint reads must not click")
        }
        async fn fill(
            &self,
            _: webjit_core::Ref,
            _: &str,
            _: bool,
        ) -> Result<webjit_core::Effect, SurfaceError> {
            panic!("endpoint reads must not fill")
        }
        async fn select(
            &self,
            _: webjit_core::Ref,
            _: &str,
        ) -> Result<webjit_core::Effect, SurfaceError> {
            panic!("endpoint reads must not select")
        }
        async fn key(&self, _: &str) -> Result<webjit_core::Effect, SurfaceError> {
            panic!("endpoint reads must not send keys")
        }
        async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
            panic!("endpoint reads must not scroll")
        }
        async fn settle(&self) -> Result<bool, SurfaceError> {
            Ok(true)
        }
        async fn url(&self) -> Result<String, SurfaceError> {
            Ok("https://example.test/".into())
        }
        async fn tree(&self) -> Result<Tree, SurfaceError> {
            Ok(Tree {
                url: "https://example.test/".into(),
                ..Default::default()
            })
        }
        async fn sdk_fetch(
            &self,
            _: &str,
            _: &str,
            _: Value,
            _: Value,
            _: Value,
        ) -> Result<Value, SurfaceError> {
            self.fetched.fetch_add(1, Ordering::Relaxed);
            Ok(json!({"status":200,"body":"<h1>HTML-BOOK-17</h1>"}))
        }
        async fn js(&self, expr: &str) -> Result<Value, SurfaceError> {
            assert!(expr.contains("HTML-BOOK-17") && expr.contains("DOMParser"));
            self.lifted.fetch_add(1, Ordering::Relaxed);
            Ok(json!([{"title":"HTML-BOOK-17"}]))
        }
    }
    struct Library;
    impl FunctionLibrary for Library {
        fn prelude(&self, _: &str, _: &str) -> Result<String, String> {
            Ok(String::new())
        }
        fn search(&self, _: &str, _: &str, _: &str, _: usize) -> Result<Value, String> {
            Ok(json!([]))
        }
        fn resolve(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &BTreeMap<String, Value>,
        ) -> Result<FunctionPlan, String> {
            Ok(FunctionPlan {
                id: "html".into(),
                name: "html".into(),
                writes: vec![],
                body: FunctionBody::Endpoint {
                    endpoint: json!({"id":"html","generated":true,"function":"html","origin":"https://example.test","page_origin":"https://example.test","observed_origins":["https://example.test"],"template":"/books","method":"GET","body":null,"params":[],"graphql":null,"response_format":"html-lift","response_schema":{"type":"array","items":{"type":"object","required":["title"],"properties":{"title":{"type":"string"}}}},"row_path":[],"row_fields":[{"name":"title","path":["title"]}]}),
                    args: BTreeMap::new(),
                    tier: None,
                },
            })
        }
        fn record(
            &self,
            _: &str,
            _: &str,
            success: bool,
            tier: Option<&str>,
        ) -> Result<(), String> {
            assert!(success);
            assert_eq!(tier, Some("process"));
            Ok(())
        }
    }
    #[tokio::test]
    async fn html_endpoints_use_the_existing_lift_before_shape_checks() {
        let page = Arc::new(Html::default());
        let mut exec = Executor::new(page.clone()).with_functions(Arc::new(Library));
        let result = exec
            .run_python("rows=_functions_call('html',{})\ndone(rows)")
            .await;
        assert_eq!(result.status, Status::Done, "{}", result.reason);
        assert!(exec.proof_summary().is_some());
        assert_eq!(page.fetched.load(Ordering::Relaxed), 1);
        assert_eq!(page.lifted.load(Ordering::Relaxed), 1);
    }
}
