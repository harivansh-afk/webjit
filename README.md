# bdu

Drive Chrome over CDP from a Rust CLI or MCP server. Read typed accessibility snapshots,
execute guarded DSL programs with settling, and replay evidence-checked successes from a local registry.

```sh
cargo install --path cli
bdu browser start
bdu open https://example.com
bdu snapshot -i
bdu skills get
```

`bdu program` executes DSL from stdin without a model. `bdu run "<goal>"` uses
Anthropic or an OpenAI-compatible provider; configure `ANTHROPIC_API_KEY` or
`BDU_PROVIDER=openai` and `OPENAI_API_KEY`. Use `BDU_MODEL` to select the model.
`bdu mcp` serves tools over stdio.

The workspace contains `cli` and the `core`, `cdp`, `lift`, `settle`, `program`,
`model`, and `registry` crates. `chromium` contains the optional native Agent patch.
