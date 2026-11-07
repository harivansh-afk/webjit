//! Python raw_data handlers.
use super::dispatch::arguments;
use super::*;
impl Executor {
    pub(super) async fn raw_host(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
    ) -> Result<Obj, String> {
        let names =
            arguments(name).ok_or_else(|| format!("NameError: unknown host function {name}"))?;
        let s = |i| string(args, i, names[i]);
        if matches!(name, "requests" | "fetch" | "js") {
            let surface = self.surface.clone();
            let mut value = match name {
                "requests" => {
                    let filter = match arg(args, 0, "filter") {
                        None => None,
                        Some(v) if v.type_name() == "NoneType" => None,
                        Some(_) => Some(s(0)?),
                    };
                    self.env(surface.requests(filter.as_deref())).await?
                }
                "js" => {
                    self.tree = None;
                    let expr = s(0)?;
                    let safe_expr = optional_attribute_read(&expr).unwrap_or_else(|| expr.clone());
                    // A stored contract admits js only when the first run proved
                    // every call read-only; anything else is refused before dispatch.
                    if self.writes.expected.is_some() && !self.writes.js_read_only {
                        let reason = "JavaScript has unclassified write effects; inspect the page and run a new program with explicit authorization".to_owned();
                        self.failure = Some(RuntimeFailure {
                            class: FailureClass::Contract,
                            phase: self.dispatch_phase,
                            message: reason.clone(),
                        });
                        self.writes.failed = Some(reason.clone());
                        return Err(reason);
                    }
                    // Fail closed: an unobserved or interrupted evaluation stays an unknown write.
                    let attempted = self.writes.attempted;
                    self.dispatched();
                    self.record_action(
                        serde_json::json!({"kind":"js","write":true,"outcome":"unknown"}),
                    );
                    let (value, effect) = self.env(surface.js_observed(&safe_expr)).await?;
                    let read_only = effect.as_ref().is_some_and(|e| {
                        !e.dom_mutated
                            && !e.navigation_started
                            && !e.url_changed
                            && !e.value_changed
                            && !e.form_submitted
                            && !e.non_get_request
                    });
                    if let Some(report) = self
                        .action_outcomes
                        .iter_mut()
                        .rev()
                        .find(|a| a["kind"] == "js")
                    {
                        if let Some(effect) = &effect {
                            report["effect"] = serde_json::json!(effect);
                        }
                        if read_only {
                            report["write"] = serde_json::json!(false);
                            report["outcome"] = serde_json::json!("read");
                        }
                    }
                    if read_only {
                        self.writes.attempted = attempted;
                    } else if self.writes.expected.is_some() {
                        // A stored read contract never covers page-changing JavaScript.
                        let reason = "JavaScript changed the page outside its stored read contract; inspect the page and run a new program with explicit authorization".to_owned();
                        self.failure = Some(RuntimeFailure {
                            class: FailureClass::Contract,
                            phase: self.dispatch_phase,
                            message: reason.clone(),
                        });
                        self.writes.failed = Some(reason.clone());
                        return Err(reason);
                    }
                    if value.is_null() {
                        self.sdk_warnings
                            .push("js read returned None (missing node or value)".into());
                    }
                    value
                }
                _ => {
                    let method = if arg(args, 1, "method").is_some() {
                        s(1)?
                    } else {
                        "GET".into()
                    };
                    let body = arg(args, 2, "body")
                        .map(|v| object_json(v, 0))
                        .transpose()?
                        .unwrap_or(serde_json::Value::Null);
                    let headers = arg(args, 3, "headers")
                        .map(|v| object_json(v, 0))
                        .transpose()?
                        .unwrap_or(serde_json::Value::Null);
                    if !headers.is_null()
                        && !headers
                            .as_object()
                            .is_some_and(|h| h.values().all(serde_json::Value::is_string))
                    {
                        return Err("TypeError: headers must be a dict of strings".into());
                    }
                    self.tree = None;
                    let fetch_url = self.env(surface.url()).await?;
                    let mut fetch_url = url::Url::parse(&fetch_url)
                        .and_then(|u| u.join(&s(0).unwrap_or_default()))
                        .map_err(|e| e.to_string())?;
                    fetch_url.set_fragment(None);
                    let mut canonical_body = body
                        .as_str()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                        .unwrap_or_else(|| body.clone());
                    canonical_body.sort_all_objects();
                    let write = crate::sdk_fetch::is_write(fetch_url.as_str(), &method, &body);
                    let contract = if write {
                        Some(self.before_write(
                            serde_json::json!([
                                "fetch",
                                fetch_url.as_str(),
                                method.to_uppercase(),
                                canonical_body.clone()
                            ]),
                            boolean(args, 5, "again", false)?,
                        )?)
                    } else {
                        None
                    };
                    crate::sdk_fetch::guard_write(
                        vars,
                        fetch_url.as_str(),
                        &method,
                        &body,
                        boolean(args, 4, "allow_write", false)?,
                        boolean(args, 5, "again", false)?,
                    )?;
                    if write {
                        self.dispatched();
                    }
                    let response = self
                        .env(surface.fetch(
                            &s(0)?,
                            &method,
                            body,
                            headers,
                            boolean(args, 4, "allow_write", false)?,
                        ))
                        .await?;
                    let bytes = response["bytes_read"]
                        .as_u64()
                        .or_else(|| response["text"].as_str().map(|t| t.len() as u64))
                        .unwrap_or_else(|| response["body"].to_string().len() as u64);
                    let complete =
                        response["truncated"] != true && response["encoding_errors"] != true;
                    // The body is program data: it counts against the fetch budget only,
                    // and evidence keeps an excerpt while grounding reads the stored text.
                    self.fetch_budget
                        .charge(&method, fetch_url.as_str(), bytes as usize)?;
                    let mut text = crate::grounding::text(&response["body"]);
                    for (key, value) in response.as_object().into_iter().flatten() {
                        if !matches!(key.as_str(), "body" | "text" | "json") {
                            text.push_str(&format!("\n{key}: {}", crate::grounding::text(value)));
                        }
                    }
                    self.fetch_bodies.push(budget::FetchBody {
                        method: method.to_uppercase(),
                        url: fetch_url.to_string(),
                        status: response["status"].as_u64(),
                        bytes,
                        complete,
                        text,
                    });
                    if !write
                        && method.eq_ignore_ascii_case("GET")
                        && response["truncated"] != true
                        && response["encoding_errors"] != true
                        && (200..300).contains(&response["status"].as_u64().unwrap_or(0))
                        && (response["body"].is_object() || response["body"].is_array())
                    {
                        let page_url = self.env(surface.url()).await?;
                        if response["cookies"] == "none"
                            || page_url == "about:blank"
                            || url::Url::parse(&page_url)
                                .is_ok_and(|p| p.origin() == fetch_url.origin())
                        {
                            let record = serde_json::json!({
                                "origin":fetch_url.origin().ascii_serialization(), "page_url":page_url,
                                "task":self.task, "program_fetch":true,
                                "request":{"url":fetch_url.as_str(),"method":"GET","transport":"process","cookies":response["cookies"],"resource_type":"Fetch","headers":{},"post_data":null},
                                "response":{"status":response["status"],"mime":"application/json","body":response["body"].to_string(),"headers":{}},
                                "action":{"kind":"fetch"}
                            });
                            self.fetch_records.push(record);
                        }
                    }
                    if let Some(key) = contract {
                        self.after_write(key, if response["status"].as_u64().is_some() && response["truncated"] != true {
                            serde_json::json!({"status":response["status"],"shape":write_contract::shape(&response["body"], &self.host_budget)?})
                        } else { serde_json::Value::Null })?;
                    }
                    let graph = if canonical_body.get("query").is_some() {
                        canonical_body
                    } else {
                        crate::sdk_fetch::url_graphql(fetch_url.as_str())
                    };
                    let query = graph["query"].as_str().unwrap_or("");
                    let mutation = graphql_parser::parse_query::<String>(query)
                        .ok()
                        .is_some_and(|doc| {
                            doc.definitions.iter().any(|d| {
                                matches!(
                                    d,
                                    graphql_parser::query::Definition::Operation(
                                        graphql_parser::query::OperationDefinition::Mutation(_)
                                    )
                                )
                            })
                        });
                    self.record_action(serde_json::json!({"kind":"fetch", "write":write,
                        "allow_write":boolean(args, 4, "allow_write", false)?, "mutation":mutation,
                        "method":method, "url":fetch_url.as_str(), "status":response["status"], "bytes":bytes,
                        "complete":complete}));
                    response
                }
            };
            if name == "fetch" {
                let reason = (value["truncated"] == true || value["encoding_errors"] == true)
                    .then_some("budget");
                value["completeness"] = completeness(reason);
            } else {
                self.host_budget.json(&value)?;
            }
            if name == "fetch" {
                if let Some(url) = value["url"].as_str() {
                    self.data_reads.push((self.call_position, url.into(), true));
                }
            } else if name == "requests" {
                for row in value.as_array().into_iter().flatten() {
                    if let Some(url) = row["url"].as_str() {
                        self.data_reads.push((self.call_position, url.into(), true));
                    }
                }
            }
            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            vars.insert(key, value.to_string());
            if name == "fetch" {
                return Ok(json_object(&value));
            }
            return self.host_json(&value);
        }

        Err(format!("NameError: unknown data function {name}"))
    }
}
