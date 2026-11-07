mod common;
use common::*;
use serde_json::json;
use webjit_jit::{generate, label, template};

#[test]
fn keyless_mechanical_rules_reject_side_effects_and_non_payloads() {
    for route in [
        "/auth",
        "/account/profile",
        "/api/cart",
        "/checkout",
        "/payment",
        "/orders/1",
        "/subscribe",
        "/deleteItem",
        "/api/update",
        "/analytics",
        "/beacon",
        "/ads",
        "/%64elete",
        "/api?action=remove",
        "/api?operation=checkout",
    ] {
        let mut es = template::templates(&[record(route, data())]);
        label::label(&mut es).unwrap();
        generate::generate(&mut es).unwrap();
        assert_eq!(es[0]["generated"], false, "{route}");
    }
    for value in [json!("text"), json!(42), json!(true), json!({}), json!([])] {
        let mut es = template::templates(&[record("/api/items", value)]);
        label::label(&mut es).unwrap();
        generate::generate(&mut es).unwrap();
        assert_eq!(es[0]["generated"], false);
    }
    for method in ["HEAD", "POST", "PUT", "PATCH", "DELETE"] {
        let mut r = record("/api/items", data());
        r["request"]["method"] = json!(method);
        let mut es = template::templates(&[r]);
        label::label(&mut es).unwrap();
        generate::generate(&mut es).unwrap();
        assert_eq!(es[0]["generated"], false, "{method}");
    }
}

#[test]
fn graphql_parser_and_operation_names_control_replay() {
    for (query, name, safe) in [
        ("query SearchItems { items { id } }", "SearchItems", true),
        ("mutation SearchItems { deleteItem }", "SearchItems", false),
        ("query DeleteItem { deleteItem }", "DeleteItem", false),
        ("query Read { account { id } }", "Read", false),
        ("subscription Read { items { id } }", "Read", false),
        ("query Read { items { id } }", "Missing", false),
        ("query Bad {", "Bad", false),
    ] {
        let mut r = record("/graphql", data());
        r["request"]["method"] = json!("POST");
        r["request"]["post_data"] = json!(json!({"operationName":name,"query":query}).to_string());
        let mut es = template::templates(&[r]);
        label::label(&mut es).unwrap();
        generate::generate(&mut es).unwrap();
        assert_eq!(es[0]["generated"], safe, "{query}");
        if safe {
            assert_eq!(es[0]["function"], "search_items");
        }
    }
}

#[test]
fn concrete_replay_path_cannot_turn_a_parameter_into_a_write() {
    let mut es = template::templates(&[record("/api/items/1", data())]);
    label::label(&mut es).unwrap();
    generate::generate(&mut es).unwrap();
    let sdk = webjit_program::sdk::Sdk {
        source: String::new(),
        endpoints: es,
    };
    let id = sdk.endpoints[0]["id"].as_str().unwrap();
    assert!(sdk
        .authorize(id, "https://example.com/api/items/2", "GET")
        .is_ok());
    assert!(sdk
        .authorize(id, "https://example.com/api/items/delete", "GET")
        .is_err());
}

#[test]
fn exploration_is_same_origin_and_refuses_write_links() {
    for url in [
        "https://example.com:444/items",
        "http://example.com/items",
        "https://evil.test/items",
        "https://u@example.com/items",
        "https://example.com/delete",
        "https://example.com/items?action=subscribe",
    ] {
        assert!(
            !webjit_jit::explore::safe_link(url, "", "https://example.com"),
            "{url}"
        );
    }
    assert!(webjit_jit::explore::safe_link(
        "https://example.com/items?page=2",
        "Next",
        "https://example.com"
    ));
}

#[test]
fn graphql_get_pins_the_operation_and_exposes_only_variables() {
    let query = "query SearchItems($q:String) { items(q:$q) { id } }";
    let mut url = url::Url::parse("https://example.com/graphql").unwrap();
    url.query_pairs_mut()
        .append_pair("query", query)
        .append_pair("operationName", "SearchItems")
        .append_pair("variables", r#"{"q":"book"}"#);
    let mut r = record("/graphql", data());
    r["request"]["url"] = json!(url.as_str());
    let mut es = template::templates(&[r.clone()]);
    label::label(&mut es).unwrap();
    let source = generate::generate_monty(&mut es).unwrap();
    assert_eq!(es[0]["generated"], true);
    assert_eq!(es[0]["params"].as_array().unwrap().len(), 1);
    assert_eq!(es[0]["params"][0]["name"], "q");
    assert!(source.contains("body = None"));
    use monty::{MontyRepl, ReplProgress};
    use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};
    let code = format!("def _sdk_fetch(id, url, method, body):\n    assert method == 'GET'\n    assert body is None\n    assert '%22fresh%22' in url\n    return {{'results':[{{'name':'Book','cost':12.5,'meta':{{'sku':'a'}}}}]}}\ndef _sdk_result(id, rows):\n    return rows\n{source}\nassert site.search_items('fresh')[0]['name'] == 'Book'\n");
    let result = MontyRepl::new(
        "graphql_get.py",
        ResourceTracker::new(ResourceLimits::default()),
        CompileOptions::default(),
    )
    .feed_start(&code, vec![], PrintWriter::Disabled);
    assert!(
        matches!(result, Ok(ReplProgress::Complete { .. })),
        "{:?}",
        result.err().map(|e| e.error.to_string())
    );

    let id = es[0]["id"].as_str().unwrap().to_owned();
    let sdk = webjit_program::sdk::Sdk {
        source: String::new(),
        endpoints: es,
    };
    assert!(sdk.authorize(&id, url.as_str(), "GET").is_ok());
    assert!(sdk.authorize_body(&id, &serde_json::Value::Null).is_ok());
    url.query_pairs_mut()
        .clear()
        .append_pair("query", "mutation DeleteItem { deleteItem }")
        .append_pair("operationName", "DeleteItem");
    assert!(sdk.authorize(&id, url.as_str(), "GET").is_err());
    r["request"]["url"] = json!(url.as_str());
    let mut es = template::templates(&[r]);
    label::label(&mut es).unwrap();
    generate::generate(&mut es).unwrap();
    assert_eq!(es[0]["generated"], false);
}

#[test]
fn object_payload_with_scalar_arrays_preserves_the_object() {
    let mut es = template::templates(&[record(
        "/api/item",
        json!({"name":"Book","tags":["fiction"]}),
    )]);
    label::label(&mut es).unwrap();
    generate::generate(&mut es).unwrap();
    assert_eq!(es[0]["generated"], true);
    assert_eq!(es[0]["row_path"], json!([]));
    assert_eq!(es[0]["row_fields"][0]["name"], "name");
}

#[test]
fn legacy_generated_flags_cannot_authorize_write_named_queries() {
    let sdk = webjit_program::sdk::Sdk {
        source: String::new(),
        endpoints: vec![json!({
            "id":"legacy", "generated":true,"safe":true,"origin":"https://example.com",
            "observed_origins":["https://example.com"],"method":"POST","template":"/graphql",
            "graphql":{"operationName":"DeleteItem","query":"query DeleteItem { deleteItem }"}
        })],
    };
    assert!(sdk
        .authorize("legacy", "https://example.com/graphql", "POST")
        .is_err());
}

#[test]
fn ordinary_search_text_is_not_a_graphql_operation() {
    let mut es = template::templates(&[record("/api/items?query=querying", data())]);
    assert!(es[0]["graphql"].is_null());
    label::label(&mut es).unwrap();
    generate::generate(&mut es).unwrap();
    assert_eq!(es[0]["generated"], true);
}

#[test]
fn sorting_order_is_distinct_from_commerce_and_write_actions() {
    use webjit_program::replay::denied_query;
    assert!(!denied_query("order", "created"));
    assert!(!denied_query("order", "activity"));
    for (key, value) in [
        ("action", "order"),
        ("order", "delete"),
        ("orders", "created"),
        ("access_token", "x"),
    ] {
        assert!(denied_query(key, value), "{key}={value}");
    }
    assert!(webjit_program::replay::denied("/orders/1"));
}
