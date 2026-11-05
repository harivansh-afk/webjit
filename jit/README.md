# Embedded site compiler

The binary embeds this Python package (excluding tests). On first use it extracts
into the webjit data directory under `jit/<content hash>`. `uv` supplies Python
>=3.12 and dependencies. No source checkout is needed.

Cold programs record data calls; ingest labels safe endpoints using the OpenAI
Decisions API and publishes a typed atlas. Warm-first executes candidates in-page
with the existing session, grades fresh rows, and phrases only accepted evidence.
Set `WEBJIT_JIT=0` to disable recording, ingest, and warm-first together.

The optional path requires uv and OPENAI_API_KEY. Missing dependencies and ingest
errors leave the user's task result unchanged. Successful ingest deletes raw
recordings; failed runs are retained within a newest-20 bound. Atlas metadata is
incremental, with bounded examples, endpoint count, label cache and audit history.

Run regression tests with `uv run --project jit pytest jit/tests`.
