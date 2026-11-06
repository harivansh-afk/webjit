use serde_json::Value;
pub fn fixtures() -> Vec<(&'static str, Value)> {
    [
        ("next", include_str!("../fixtures/next.json")),
        ("nuxt", include_str!("../fixtures/nuxt.json")),
        ("apollo", include_str!("../fixtures/apollo.json")),
        ("relay", include_str!("../fixtures/relay.json")),
        ("remix", include_str!("../fixtures/remix.json")),
        ("sveltekit", include_str!("../fixtures/sveltekit.json")),
        ("astro", include_str!("../fixtures/astro.json")),
        ("inline", include_str!("../fixtures/inline.json")),
        (
            "jsonld-product",
            include_str!("../fixtures/jsonld-product.json"),
        ),
        (
            "jsonld-article",
            include_str!("../fixtures/jsonld-article.json"),
        ),
        (
            "jsonld-event",
            include_str!("../fixtures/jsonld-event.json"),
        ),
        (
            "jsonld-graph",
            include_str!("../fixtures/jsonld-graph.json"),
        ),
        ("microdata", include_str!("../fixtures/microdata.json")),
    ]
    .into_iter()
    .map(|(name, text)| (name, serde_json::from_str(text).unwrap()))
    .collect()
}
