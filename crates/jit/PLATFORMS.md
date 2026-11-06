# Platform atlas

The compiler fingerprints a visit without probing extra URLs or calling a model.
It reads successful same-origin response headers, document generator tags and
script URLs, recorded API paths, and recognizable JSON shapes. It recognizes
MediaWiki, Discourse, WordPress, Shopify, GitLab, Mastodon, Lemmy, Canvas LMS,
Moodle, Ghost, Jira, Confluence, Zendesk, Greenhouse and Lever. Generic paths and
bundles alone can remain unknown. Confidence is a deterministic evidence score,
not a probability: the strongest signal plus ten for each additional evidence
category, capped at 100. A score below 90 or conflicting strong identities does
not grant a platform binding. Incremental visits with less evidence preserve an
established identity; conflicting evidence revokes it.

The atlas stores:

- `<host>/endpoints.json` and the existing SDK artifacts for local functions.
- `<host>/platform.json`, with identities scoped to complete HTTP(S) origins.
- `.platforms/<platform>/endpoints.json`, with relative path/query templates,
  response schemas, argument metadata, row fields and typed function signatures.
- `<host>/disabled/<function>-<scheme>-<port>.json`, with a schema failure reason
  for that function on that origin.

Compilation merges newly observed safe GET JSON endpoints into the platform
entry under a separate platform lock, with atomic file publication. HTML lifts,
POST requests and third-party endpoints remain local. Platform identities include
selector arguments such as MediaWiki's action/list/prop so unrelated operations
do not share an identity. Existing platform function and argument names survive
merges. Publishing an identical observation is byte stable.

`Sdk::load(root, url)` and `Sdk::from_user_dir(url)` retain their existing API and
return the union of host and platform functions. Generated host functions win
name clashes. The loader performs no network requests: a new host's normal
recording must first be ingested to establish its identity. That ingest can
contain just the HTML document; no destination API sample is needed. The current
CLI ingests recordings after a program completes, so the next program can use
the shared functions.

Binding sets the endpoint origin to the current page's exact origin, drops
source-host request headers and examples, and uses only that host's observed
origins. Existing runtime checks still authorize concrete URLs, methods, query
operations and redirects. A platform response must pass its compiled schema
before rows reach the program. A mismatch fails the call and atomically records
a disable reason. Calls from the already loaded SDK are then refused, and later
loads omit that binding. Other hosts and the shared schema remain available.
A local compilation can supply a host-specific replacement.

`tests/platform.rs` contains hermetic passive-fingerprint, binding, safety,
merge, precedence, migration and disable fixtures. The ignored cross-host tests
in `tests/browser.rs` require `WEBJIT_CDP` pointing at disposable stock Chromium.
They compile a real recording program on the source, ingest only a document
from the destination, verify that the shared entry is unchanged, execute a
`site` call, and check that the live request reached the destination origin.
