mod common;
use common::*;
use serde_json::{json, Value};
use webjit_jit::{answerability, generate::*, live, naming, pagination, ssr, template::*};
#[test]
fn ids_query_and_schema_union() {
    let es = templates(&[
        record("/api/items/123?q=book&page=1", data()),
        record(
            "/api/items/456?page=2&q=pen",
            json!({"results":[{"name":"Pen","cost":null}]}),
        ),
    ]);
    assert_eq!(es.len(), 1);
    assert_eq!(es[0]["template"], "/api/items/{path_3}?page={page}&q={q}");
    assert_eq!(es[0]["params"][0]["type"], "int");
    assert_eq!(
        es[0]["response_schema"]["properties"]["results"]["items"]["properties"]["cost"]["type"],
        json!(["null", "number"])
    );
}
#[test]
fn uuid_hex_varying_and_query_keys() {
    for (a, b) in [
        (
            "550e8400-e29b-41d4-a716-446655440000",
            "550e8400-e29b-41d4-a716-446655440001",
        ),
        ("deadbeef", "abcdefaa"),
        ("blue-book", "red-book"),
    ] {
        let es = templates(&[
            record(&format!("/api/items/{a}"), data()),
            record(&format!("/api/items/{b}"), data()),
        ]);
        assert_eq!(es.len(), 1);
        assert!(es[0]["template"].as_str().unwrap().contains("{path_3}"));
    }
    assert_eq!(
        templates(&[record("/api?q=x", data()), record("/api?sort=x", data())]).len(),
        2
    );
}
#[test]
fn varying_middle_segment() {
    assert_eq!(
        templates(&[
            record("/api/books/blue/details", data()),
            record("/api/books/red/details", data())
        ])[0]["template"],
        "/api/books/{path_3}/details"
    );
}
#[test]
fn graphql_operations() {
    assert!(gql_safe(&json!({"query":"query { items { id } }"})));
    assert!(!gql_safe(&json!({"query":"mutation { deleteItem(id:1) }"})));
    assert!(!gql_safe(
        &json!({"operationName":"Search","extensions":{}})
    ));
    let rs = ["Search", "Detail"]
        .iter()
        .map(|op| {
            let mut r = record("/graphql", data());
            r["request"]["method"] = json!("POST");
            r["request"]["post_data"] = json!(
                json!({"operationName":op,"query":format!("query {op} {{ items {{ id }} }}")})
                    .to_string()
            );
            r
        })
        .collect::<Vec<_>>();
    assert_eq!(templates(&rs).len(), 2);
}
#[test]
fn mime_variants_do_not_duplicate_ids() {
    let a = record("/api", data());
    let mut b = a.clone();
    b["response"] = json!({"status":503,"mime":"text/html","body":"unavailable"});
    let es = templates(&[a, b]);
    assert_eq!(es.len(), 1);
    assert_eq!(es[0]["observations"], 2);
}
#[test]
fn no_body_not_schema() {
    let mut r = record("/api", data());
    r["response"]["body_truncated"] = json!(true);
    assert_eq!(templates(&[r])[0]["response_samples"], json!([]));
}
#[test]
fn typed_rows_replay_and_page_helper() {
    let mut es = labelled(&[record("/api/items/123?q=book&page=1", data())]);
    let source = generate(&mut es);
    let e = &es[0];
    let rows = webjit_program::sdk::rows(e, &data()).unwrap();
    assert_eq!(rows[0], json!({"title":"Book","price":12.5,"meta_sku":"a"}));
    assert!(source.contains(&format!("{}_pages", e["function"].as_str().unwrap())));
    assert!(!source.contains("import "));
}
#[test]
fn examples_prefer_replayable_observation() {
    let mut a = record("/api/items/1", data());
    a["response"] = json!({"status":204,"body":null,"body_truncated":true});
    let b = record("/api/items/2", data());
    assert_eq!(generated(&[a, b])[0]["params"][0]["example"], "2");
}
#[test]
fn content_rows_not_filter_metadata() {
    let es = generated(&[record(
        "/api",
        json!({"fq":["type:campground"],"results":[{"name":"Alpine Ridge","cost":12.5}]}),
    )]);
    assert_eq!(es[0]["row_path"], json!(["results"]));
}
#[test]
fn null_and_builtin_field_names() {
    let es = generated(&[record(
        "/api",
        json!({"results":[{"str":null,"name":"Book","__typename":"Product"}]}),
    )]);
    assert!(es[0]["row_fields"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["name"] == "field__typename"));
}
#[test]
fn schema_deopt() {
    let es = generated(&[record("/api", data())]);
    assert!(webjit_program::sdk::validate(
        &json!({"results":[{"cost":"oops"}]}),
        &es[0]["response_schema"],
        "$"
    )
    .is_err());
}
#[test]
fn unsafe_and_cross_origin() {
    for method in ["DELETE", "PUT", "PATCH", "POST"] {
        let mut es = labelled(&[record("/api", data())]);
        es[0]["method"] = json!(method);
        es[0]["safe_probability"] = json!(0.9);
        generate(&mut es);
        assert_eq!(es[0]["generated"], false);
    }
    let mut es = labelled(&[record("/api", data())]);
    es[0]["origin"] = json!("https://evil.example");
    assert_eq!(replay_reason(&es[0]), Some("unobserved origin"));
}
#[test]
fn mutation_rejected_even_labelled_safe() {
    let mut es = labelled(&[record("/graphql", data())]);
    es[0]["graphql"] = json!({"query":"mutation { erase }"});
    assert_eq!(replay_reason(&es[0]), Some("GraphQL is not a proven query"));
}
#[test]
fn encoding_and_exact_replay() {
    let es = generated(&[record("/api?q=a%26b%20%C3%A9", data())]);
    let args = answerability::example_args(&es[0]).unwrap();
    assert_eq!(
        live::request(&es[0], &args).unwrap().0,
        "https://example.com/api?q=a%26b%20%C3%A9"
    );
    assert_ne!(
        live::request(&es[0], &[json!("unseen")]).unwrap().0,
        es[0]["examples"][0]["url"]
    );
}
#[test]
fn graphql_error_payload_is_not_a_data_row() {
    let mut es = labelled(&[record(
        "/graphql",
        json!({"errors":[{"message":"backend failed"}]}),
    )]);
    es[0]["graphql"] = json!({"query":"query { items }"});
    assert_eq!(
        replay_reason(&es[0]),
        Some("no error-free GraphQL response sample")
    );
}
#[test]
fn graphql_body_variables() {
    let mut r = record("/graphql", data());
    r["request"]["post_data"]=json!(json!({"query":"query Search($q:String){items(q:$q){id}}","operationName":"Search","variables":{"q":"123"}}).to_string());
    let e = generated(&[r]).remove(0);
    assert_eq!(e["params"][0]["type"], "str");
    let (_, body) = live::request(&e, &[json!("456")]).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(body.as_str().unwrap()).unwrap()["variables"]["q"],
        "456"
    );
}
#[test]
fn identifier_collision() {
    let es = generated(&[record("/api?class=x&a-b=z&a_b=y", data())]);
    let names = es[0]["params"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["python_name"].as_str().unwrap())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(names.len(), 3);
    assert_eq!(identifier("class"), "p_class");
}
#[test]
fn observed_provider_origin_allowed_unobserved_rejected() {
    let mut r = record("/api?q=x", data());
    r["request"]["url"] = json!("https://weather.example/api?q=x");
    let mut es = generated(&[r]);
    assert_eq!(es[0]["generated"], true);
    es[0]["origin"] = json!("https://unseen.example");
    assert!(replay_reason(&es[0]).is_some());
}
#[test]
fn lift_main_content_and_resolve_links() {
    let v=ssr::lift_html("<html><title>Fever</title><body><nav>Noise</nav><main><h1>Fever symptoms</h1><p>Chills</p><a href='/causes'>Causes</a><script>secret</script><table><tr><th>Age</th><td>Adult</td></tr></table></main></body></html>","https://medical.example/search").unwrap();
    assert_eq!(v["title"], "Fever");
    assert_eq!(
        v["links"],
        json!([{"text":"Causes","href":"https://medical.example/causes"}])
    );
    assert_eq!(v["tables"], json!([[["Age", "Adult"]]]));
    assert!(!v.to_string().contains("secret"));
    assert!(!v.to_string().contains("Noise"));
}
#[test]
fn table_spans_preserve_column_meaning() {
    let v=ssr::lift_html("<main><table><tr><th>A</th><th>B</th></tr><tr><td colspan='2'>23kg</td></tr></table></main>","https://example.com").unwrap();
    assert_eq!(v["tables"][0], json!([["A", "B"], ["23kg", "23kg"]]));
}
#[test]
fn oversized_html_replays_recorded_lift() {
    let mut r = record("/detail/123", data());
    r["request"]["resource_type"] = json!("Document");
    let v = ssr::lift_html("<main><p>Chills</p></main>", "https://example.com").unwrap();
    r["response"] = json!({"status":200,"mime":"text/html","body":null,"body_truncated":true,"body_lifted":v,"body_lifted_format":"webjit-main-v1"});
    assert_eq!(response_value(&r), v);
}
#[test]
fn label_evidence_prioritizes_actual_rows() {
    let e=templates(&[record("/api",json!({"search":{"searchDefinition":{"config":"x".repeat(9000)},"searchResults":{"provider":{"results":[{"name":"Dr Example"}]}}}}))]).remove(0);
    assert!(webjit_jit::label::plan(&e).2["response_sample"]
        .as_str()
        .unwrap()
        .contains("Dr Example"));
}
#[test]
fn single_entity_field_labels_use_raw_paths() {
    let mut es = labelled(&[record(
        "/graphql",
        json!({"data":{"product":{"name":"Book"}}}),
    )]);
    es[0]["field_labels"] = json!([{"path":["data","product","name"],"semantics":"title"}]);
    generate(&mut es);
    assert_eq!(es[0]["row_path"], json!(["data", "product"]));
    assert_eq!(es[0]["row_fields"][0]["name"], "title");
}
#[test]
fn cursor_uses_response_token() {
    let mut es = labelled(&[
        record(
            "/api?cursor=&size=1",
            json!({"results":[{"name":"A"}],"nextCursor":"b"}),
        ),
        record(
            "/api?cursor=b&size=1",
            json!({"results":[{"name":"B"}],"nextCursor":null}),
        ),
    ]);
    generate(&mut es);
    assert_eq!(es[0]["pagination"]["mode"], "cursor");
    es[0]
        .as_object_mut()
        .unwrap()
        .shift_remove("pagination_observations");
    generate(&mut es);
    assert_eq!(es[0]["pagination"]["response_path"], json!(["nextCursor"]));
}
#[test]
fn growing_size_deduplicates_prefix() {
    let mut es = labelled(&[
        record("/api?size=1", json!({"results":[{"name":"A"}]})),
        record(
            "/api?size=2",
            json!({"results":[{"name":"A"},{"name":"B"}]}),
        ),
    ]);
    es[0]["params"][0]["semantics"] = json!("size");
    generate(&mut es);
    assert_eq!(
        es[0]["pagination"],
        json!({"mode":"growing_size","param_index":0,"increment":1,"observed":true})
    );
}
#[test]
fn no_size_continuation_without_observation() {
    let mut es = labelled(&[record("/api?size=1", data())]);
    es[0]["params"][0]["semantics"] = json!("size");
    assert!(pagination::infer(&es[0], &["results".into()]).is_null());
}
#[test]
fn resource_and_parameters() {
    assert_eq!(
        naming::noun(&json!({"template":"/recipe/{path_2}/banana-bread/","params":[]})),
        "recipe"
    );
    assert_eq!(
        naming::parameter(&json!({"name":"path_2","semantics":"id"}), "recipe"),
        "recipe_id"
    );
    assert_eq!(
        naming::parameter(&json!({"name":"query","semantics":"query"}), "recipe"),
        "q"
    );
}
#[test]
fn doc_fields_actions_bounded() {
    let e = json!({"semantics":"detail","noun":"recipe","method":"GET","template":"/recipe/{id}","params":[],"row_fields":[{"name":"title","type":"str","path":["name"]}],"actions":[{"kind":"click"}]});
    let doc = naming::documentation(&e, "RecipeRow", &json!([{"name":"a".repeat(1000)}]));
    assert!(doc.contains("click"));
    assert!(doc.len() < 550);
}
#[test]
fn generator_brief_collision_and_dictionary_variant() {
    let mut es = labelled(&[record("/recipe/1", json!({"name":"Bread"}))]);
    es[0]["semantics"] = json!("detail");
    es[0]["params"][0]["semantics"] = json!("id");
    let mut second = es[0].clone();
    second["id"] = json!("e_two");
    es.push(second);
    let source = generate(&mut es);
    assert_eq!(es[0]["function"], "detail_recipe");
    assert_eq!(es[1]["function"], "detail_recipe_2");
    assert!(source.contains("recipe_id: int"));
    let monty = generate_monty(&mut es);
    assert!(!monty.contains("yield"));
    assert_eq!(monty.matches("class ").count(), 1);
}
#[test]
fn plain_namespace_and_schema_deopt_preserve_cpython() {
    let mut es = labelled(&[record("/api", data())]);
    let python = generate(&mut es);
    let monty = generate_monty(&mut es);
    assert!(python.contains("@dataclass"));
    assert!(!python.contains("json.loads"));
    assert!(!monty.contains("class Deopt("));
    assert!(monty.contains("json.loads"));
    assert!(monty.contains("SDK schema mismatch"));
}
#[test]
fn generated_monty_executes_recorded_rows_and_schema_deopts() {
    use monty::{MontyRepl, ReplProgress};
    use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};
    let mut es = labelled(&[record("/api", data())]);
    let source = generate_monty(&mut es);
    for bad in [false, true] {
        let response = if bad {
            json!({"results":[{"name":42,"cost":"oops"}]})
        } else {
            data()
        };
        let code=format!("import json\ndef _sdk_fetch(*args):\n    return json.loads({})\ndef _sdk_result(endpoint, rows):\n    return rows\n{}\nresult = site.{}()\nassert result[0]['title'] == 'Book'\nassert result[0]['price'] == 12.5\n",naming::repr(&json!(response.to_string())),source,es[0]["function"].as_str().unwrap());
        let result = MontyRepl::new(
            "fixture.py",
            ResourceTracker::new(ResourceLimits::default()),
            CompileOptions::default(),
        )
        .feed_start(&code, vec![], PrintWriter::Disabled);
        if bad {
            assert!(result.is_err());
        } else {
            assert!(
                matches!(result, Ok(ReplProgress::Complete { .. })),
                "{:?}",
                result.err().map(|e| e.error.to_string())
            );
        }
    }
}
