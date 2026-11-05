mod common;
use common::*;
use serde_json::json;
use webjit_jit::{answerability, arguments::*, explore, links, live};
#[test]
fn typed_goal_arguments() {
    let eps = generated(&[record("/api/items/123?q=book&page=1", data())]);
    let goal = "Find \"New York\" books on 2026-11-04 with price 25";
    let values = goal_values(goal);
    for s in ["New York", "2026-11-04", "25"] {
        assert!(values.contains(&s.into()))
    }
    for s in ["New Delhi", "July 5, 2027"] {
        assert!(goal_values("Visit 'New Delhi' on July 5, 2027").contains(&s.into()))
    }
    let (qs, bindings) = argument_questions(&eps, goal);
    let name = qs
        .iter()
        .find(|q| q["name"].as_str().unwrap().ends_with("_2"))
        .unwrap()["name"]
        .as_str()
        .unwrap();
    assert_eq!(
        argument_candidates(&eps, &bindings, &json!({name:{"choice":"\"New York\""}}))[0]["args"]
            [2],
        "New York"
    );
}
#[test]
fn signed_and_grouped_goal_numbers() {
    let v = goal_values("Between -5 and 25,000 dollars");
    assert!(v.contains(&"-5".into()));
    assert!(v.contains(&"25000".into()));
}
#[test]
fn live_href_and_id_edges() {
    let e = detail();
    assert_eq!(
        detail_candidates(
            &json!({"rows":[{"href":"/api/item/42"}]}),
            std::slice::from_ref(&e),
            4,
            ""
        )[0]["args"],
        json!([42])
    );
    assert_eq!(
        detail_candidates(
            &json!({"rows":[{"id":43}]}),
            std::slice::from_ref(&e),
            4,
            ""
        )[0]["args"],
        json!([43])
    );
    assert!(detail_candidates(
        &json!({"rows":[{"href":"https://evil.example/api/item/42"}]}),
        &[e],
        4,
        ""
    )
    .is_empty());
}
#[test]
fn href_query_identifier() {
    let mut e = detail();
    e["template"] = json!("/api/item?id={id}");
    e["params"][0]["location"] = json!("query");
    assert_eq!(
        detail_candidates(
            &json!({"rows":[{"href":"/api/item?id=42"}]}),
            std::slice::from_ref(&e),
            4,
            ""
        )[0]["args"],
        json!([42])
    );
    assert!(detail_candidates(
        &json!({"rows":[{"href":"/api/item?id=wrong-type"}]}),
        &[e],
        4,
        ""
    )
    .is_empty());
}
#[test]
fn entity_detail_chain_prioritizes_matching_live_row() {
    assert_eq!(
        detail_candidates(
            &json!({"rows":[{"name":"Other campground","id":1},{"name":"Alley Spring","id":9}]}),
            &[detail()],
            1,
            "Find rules and cancellation for Alley Spring"
        )[0]["args"],
        json!([9])
    );
}
#[test]
fn live_url_survives_matching_multiple_detail_endpoints() {
    let a = detail();
    let mut b = a.clone();
    b["id"] = json!("two");
    b["function"] = json!("detail_two");
    let cs = detail_candidates(
        &json!({"rows":[{"url":"https://example.com/api/item/9"}]}),
        &[a, b],
        4,
        "",
    );
    assert_eq!(cs.len(), 2);
    assert!(cs.iter().all(|c| c["args"] == json!([9])));
}
#[test]
fn explicit_dates_use_observed_wire_encoding() {
    let goal = "Find the closing price on March 17, 2023.";
    for (name, example, want) in [
        ("start_date", json!("2024-01-01"), "2023-03-17"),
        ("start_time", json!(1704067200_i64), "1679011200"),
        ("start_time", json!(1704067200000_i64), "1679011200000"),
    ] {
        assert_eq!(
            encoded_dates(goal, &json!({"name":name,"example":example})),
            vec![want.to_owned()]
        );
    }
    assert!(encoded_dates(goal, &json!({"name":"product_id","example":1704067200})).is_empty());
}
#[test]
fn bad_detail_example_does_not_abort_other_endpoints() {
    let mut bad = detail();
    bad["params"][0]["example"] = json!("untargeted");
    assert_eq!(
        detail_candidates(&json!({"rows":[{"id":9}]}), &[bad, detail()], 4, "")[0]["args"],
        json!([9])
    );
}
#[test]
fn invalid_recorded_integer_does_not_abort_other_candidates() {
    let mut good = record("/api/item/1", data());
    good["request"]["method"] = json!("GET");
    let mut bad = good.clone();
    bad["request"]["url"] = json!("https://example.com/api/item/untargeted");
    let mut e = detail();
    e["method"] = json!("GET");
    assert_eq!(
        answerability::recorded_args(&e, &[bad.clone(), good]).unwrap(),
        vec![json!(1)]
    );
    assert_eq!(
        answerability::recorded_args(&e, &[bad]).unwrap(),
        vec![json!(1)]
    );
}
#[test]
fn sort_and_filter_options_preserve_wire_values() {
    let mut e = detail();
    e["params"] = json!([{"name":"sort","type":"str","example":"MOST_RECENT","semantics":"sort"},{"name":"cat","type":"str","example":"apa","semantics":"filter"}]);
    e["examples"] = json!([{"url":"https://example.com/search?sort=MOST_HELPFUL&cat=apa"}]);
    let (qs, bindings) = argument_questions(
        std::slice::from_ref(&e),
        "Browse apartments sorted by most helpful",
    );
    assert_eq!(qs.len(), 2);
    assert!(bindings.to_string().contains("MOST_HELPFUL"));
    assert!(bindings.to_string().contains("apa"));
    e["examples"] = json!([]);
    let (_, b) = argument_questions(&[e], "Open the most helpful 5-star reviews");
    let sort = &b["detail_arg_0"][2];
    assert!(sort.to_string().contains("MOST_HELPFUL"));
    assert!(!sort.to_string().contains("MOST_HELPFUL_5_STAR"));
    assert!(!sort.to_string().contains("most helpful"));
}
#[test]
fn literal_detail_url_is_a_valid_live_edge() {
    let mut e = detail();
    e["template"] = json!("/recipe/bread");
    e["params"] = json!([]);
    assert_eq!(
        detail_candidates(
            &json!({"rows":[{"url":"https://example.com/recipe/bread"}]}),
            std::slice::from_ref(&e),
            4,
            ""
        )[0]["args"],
        json!([])
    );
    assert!(detail_candidates(
        &json!({"rows":[{"url":"https://evil.example/recipe/bread"}]}),
        &[e],
        4,
        ""
    )
    .is_empty());
}
#[test]
fn candidates_observed_and_goal() {
    let mut es = generated(&[record("/search?q=bread", data())]);
    es[0]["function"] = json!("search_recipes");
    let cs = answerability::candidates(
        &es,
        &[record("/search?q=cake", data())],
        Some("banana bread"),
    );
    assert!(cs.iter().any(|c| c["args"] == json!(["cake"])));
    assert!(cs.iter().any(|c| c["args"] == json!(["banana bread"])));
    assert!(answerability::noun_choices("Search for banana bread").contains(&"banana bread".into()));
}
#[test]
fn linked_sequence() {
    let es = vec![
        json!({"id":"s","semantics":"search"}),
        json!({"id":"d","semantics":"detail","origin":"https://example.com","template":"/recipe/{id}","params":[{"name":"id","location":"path"}]}),
    ];
    let mut cs = vec![
        json!({"endpoint":"s","function":"search_recipes","args":["bread"],"replayed":true,"rows":[{"links":[{"href":"https://example.com/recipe/1"}]}]}),
        json!({"endpoint":"d","function":"detail_recipe","args":[1],"replayed":true,"rows":[{"rating":4.8}]}),
    ];
    assert_eq!(
        answerability::linked_sequences(&cs, &es)[0]["args"],
        json!([["bread"], [1]])
    );
    cs[0]["rows"] = json!([]);
    assert!(answerability::linked_sequences(&cs, &es).is_empty());
}
#[test]
fn exploration_links_fail_closed() {
    let root = "https://shop.example";
    assert!(explore::safe_link(
        &format!("{root}/products?sort=price"),
        "Products",
        root
    ));
    for path in ["/cart", "/do?operation=delete", "/account", "/buy-now"] {
        assert!(!explore::safe_link(
            &format!("{root}{path}"),
            "Details",
            root
        ));
    }
    assert!(!explore::safe_link(
        "https://other.example/list",
        "List",
        root
    ));
    assert!(!explore::safe_link("javascript:alert(1)", "Details", root));
}
#[test]
fn exploration_request_safety() {
    assert!(explore::safe_request(&json!({"method":"GET"}), &[]));
    assert!(!explore::safe_request(&json!({"method":"POST"}), &[]));
    for (query, allowed) in [
        ("mutation { buy }", false),
        ("query { products { id } }", true),
    ] {
        assert_eq!(
            explore::safe_request(
                &json!({"method":"POST","postData":json!({"query":query}).to_string()}),
                &[]
            ),
            allowed
        );
    }
}
#[test]
fn exploration_excludes_creation_and_subscription_routes() {
    for path in [
        "/recipes/new",
        "/premium",
        "/subscription/new",
        "/create",
        "/wishlist",
        "/edit",
    ] {
        assert!(!explore::safe_link(
            &format!("https://example.com{path}"),
            "Continue",
            "https://example.com"
        ));
    }
}
#[test]
fn login_aliases_are_excluded_even_with_generic_link_text() {
    for path in ["/signin", "/signup", "/account", "/accounts/profile"] {
        assert!(!explore::safe_link(
            &format!("https://example.com{path}"),
            "Continue",
            "https://example.com"
        ));
    }
}
fn html_endpoint() -> serde_json::Value {
    json!({"id":"detail","response_format":"html-lift","semantics":"detail","method":"GET","origin":"https://example.com","template":"/item/{id}?lang={lang}","params":[{"name":"id","location":"path","type":"str"},{"name":"lang","location":"query","type":"str"}]})
}
#[test]
fn html_sdk_document_proof_uses_exact_live_arguments() {
    let mut c = json!({"endpoint":"detail","args":["hello world","en"],"rows":[{"text_blocks":["Actual document content"]}]});
    live::tag_document(&mut c, &[html_endpoint()], "Open the document");
    assert_eq!(
        c["fetched_document"],
        "https://example.com/item/hello%20world?lang=en"
    );
    assert!(c["rows"].to_string().contains("Actual document content"));
}
#[test]
fn empty_or_link_only_html_is_not_document_content() {
    for rows in [
        json!([]),
        json!([{"title":"Document","links":[{"href":"/actual.pdf"}]}]),
        json!([{"text_blocks":[],"tables":[]}]),
    ] {
        let mut c = json!({"endpoint":"detail","args":["doc","en"],"rows":rows});
        live::tag_document(&mut c, &[html_endpoint()], "Open the document");
        assert!(c["fetched_document"].is_null());
    }
}
#[test]
fn document_links_require_content_and_observed_origin() {
    use base64::Engine;
    let goal = "Open the form 8843 for tax year 2022";
    assert!(links::document_goal(goal));
    assert!(!links::document_goal("Find a link to the form"));
    let rows = json!([{"text":"Form 8843 2022","href":"https://irs.example/f8843--2022.pdf"},{"text":"Form 8843 2022","href":"https://evil.example/form.pdf"}]);
    let links = links::ranked_links(
        &rows,
        goal,
        "https://irs.example/",
        &std::collections::HashSet::from(["https://irs.example".into()]),
        3,
    );
    assert_eq!(links.len(), 1);
    for (html, ok) in [
        ("<main><p>Form 8843, tax year 2022</p></main>", true),
        ("<html><body></body></html>", false),
    ] {
        let response = json!({"url":links[0]["url"],"mime":"text/html","base64":base64::engine::general_purpose::STANDARD.encode(html)});
        assert_eq!(webjit_jit::links::lift_document(&response).is_ok(), ok);
    }
}
