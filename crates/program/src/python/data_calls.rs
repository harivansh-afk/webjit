//! Python data_calls handlers.
use super::dispatch::arguments;
use super::*;
impl Executor {
    pub(super) async fn sdk_host(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
    ) -> Result<Obj, String> {
        let names =
            arguments(name).ok_or_else(|| format!("NameError: unknown host function {name}"))?;
        let s = |i| string(args, i, names[i]);
        if name == "_sdk_start" {
            let id = s(0)?;
            let endpoint = self.sdk.as_ref().ok_or("no SDK loaded")?.endpoint(&id)?;
            self.host_budget.json(endpoint)?;
            let values = arg(args, 1, "values")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            self.sdk_events.push(serde_json::json!({"id":id,"function":endpoint["function"],"args":values,"success":false}));
            if values
                .as_array()
                .into_iter()
                .flatten()
                .any(|v| v == "__ARG_MISSING__")
            {
                return Err(format!(
                    "SDK missing arguments: {}",
                    crate::sdk::argument_help(endpoint)
                ));
            }
            return Ok(Obj::none());
        }
        if name == "_sdk_fetch" {
            let id = s(0)?;
            let url = s(1)?;
            let method = s(2)?;
            let sdk = self.sdk.as_ref().ok_or("no SDK loaded")?;
            self.host_budget.json(sdk.endpoint(&id)?)?;
            sdk.authorize(&id, &url, &method).map_err(|e| {
                format!(
                    "{e}; allowed observed origins: {}",
                    sdk.allowed_origins().join(", ")
                )
            })?;
            let body = arg(args, 3, "body")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            self.sdk.as_ref().unwrap().authorize_body(&id, &body)?;
            self.sdk_calls += 1;
            let surface = self.surface.clone();
            let (mut headers, options) = self.sdk.as_ref().unwrap().replay_options(&id, &url)?;
            if !body.is_null() && headers.get("content-type").is_none() {
                headers["content-type"] = serde_json::json!("application/json");
            }
            let response = self
                .env(surface.sdk_fetch(&url, &method, body, headers, options))
                .await?;
            self.host_budget.json(&response)?;
            crate::sdk::complete_response(&response)?;
            let status = response["status"].as_u64().unwrap_or(0);
            let response = if (200..300).contains(&status) {
                serde_json::json!({"_sdk_http":status,"value":response["body"]})
            } else {
                serde_json::json!({"_sdk_http":status,"error":format!("SDK HTTP {status}; body: {}", response["body"].to_string().chars().take(200).collect::<String>())})
            };
            let value = if let Some(status) = response.get("_sdk_http") {
                if let Some(event) = self.sdk_events.last_mut() {
                    event["http_status"] = status.clone();
                }
                if let Some(error) = response.get("error").and_then(|v| v.as_str()) {
                    return Err(format!(
                        "{error}; allowed observed origins: {}",
                        self.sdk.as_ref().unwrap().allowed_origins().join(", ")
                    ));
                }
                response["value"].clone()
            } else {
                response
            }; // Surface test doubles may supply the decoded response directly.
            self.sdk_responses.insert(id, (url, value.clone()));
            return self.host_json(&value);
        }
        if name == "lift_html" {
            let html = s(0)?;
            let url = s(1)?;
            let expr = format!(
                "({})({}, {})",
                include_str!("../lift_html.js"),
                serde_json::json!(html),
                serde_json::json!(url)
            );
            let surface = self.surface.clone();
            let id = self
                .sdk_responses
                .iter()
                .find(|(_, (u, v))| u == &url && v.as_str() == Some(&html))
                .map(|(id, _)| id.clone())
                .ok_or("HTML lift must use the fetched SDK response")?;
            let value = self.env(surface.js(&expr)).await?;
            self.sdk_responses.insert(id, (url, value.clone()));
            return self.host_json(&value);
        }
        if name == "_sdk_result" {
            let id = s(0)?;
            let endpoint = self.sdk.as_ref().ok_or("no SDK loaded")?.endpoint(&id)?;
            self.host_budget.json(endpoint)?;
            let (_, response) = self
                .sdk_responses
                .remove(&id)
                .ok_or("SDK result requires a live fetch in this run")?;
            let mut value = crate::sdk::rows(endpoint, &response)?;
            let warning = crate::sdk::validate(&response, &endpoint["response_schema"], "$")
                .err()
                .or_else(|| {
                    (!endpoint["graphql"].is_null()
                        && response["errors"].as_array().is_some_and(|a| !a.is_empty()))
                    .then(|| "SDK GraphQL response contains errors".to_owned())
                });
            let claimed = arg(args, 1, "rows")
                .map(|v| object_json(v, 0))
                .transpose()?
                .ok_or("missing SDK rows")?;
            if !claimed.is_null() && value != claimed {
                return Err("SDK result differs from fetched response".into());
            }
            if let Some(warning) = &warning {
                self.sdk_warnings.push(format!(
                    "{}: {warning}",
                    endpoint["function"].as_str().unwrap_or(&id)
                ));
                if let Some(rows) = value.as_array_mut() {
                    for row in rows {
                        row["_schema_warning"] = serde_json::json!(warning);
                    }
                }
            }
            if let Some(event) = self.sdk_events.iter_mut().rev().find(|e| e["id"] == id) {
                event["success"] = serde_json::json!(true);
                event["rows"] = serde_json::json!(value.as_array().map_or(0, Vec::len));
                event["schema_warning"] = serde_json::json!(warning);
            }
            let key = format!(
                "sdk{}",
                vars.keys().filter(|k| k.starts_with("sdk")).count() + 1
            );
            vars.insert(key, value.to_string());
            let base = self.env(self.surface.clone().url()).await?;
            self.remember_json_urls(&value, &base);
            return self.host_json(&value);
        }
        Err(format!("NameError: unknown SDK function {name}"))
    }
}
