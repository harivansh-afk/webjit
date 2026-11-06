# Cross-host platform acceptance, 2026-11-06

Stock Chromium: `Chrome/149.0.7827.114`; disposable profile in this worktree's
`.local/data/webjit/profile`, with XDG state and runtime directories under
`.local/`. The profile was fresh before these two tests. CDP used loopback port
43295. The owned browser was stopped afterward (`running: false`).

Each source was visited in Chromium and a normal read-only webjit recording
program fetched the API route below. The real responses were compiled locally.
The destination was absent from the temporary atlas. Only its HTML document
was ingested to fingerprint it: no destination API response trained the shared
function. The test asserted that the shared platform entry stayed byte-identical
before running the destination program, then checked the live GET response.

- MediaWiki source: `https://en.wikipedia.org/w/api.php?action=query&list=search&srsearch=Rust&format=json&srlimit=3`
- WordPress source: `https://wptavern.com/wp-json/wp/v2/search?search=wordpress&per_page=3`

Command (exit 0, two passed):

```sh
export XDG_DATA_HOME=$PWD/.local/data XDG_STATE_HOME=$PWD/.local/state XDG_RUNTIME_DIR=$PWD/.local/run
WEBJIT_CDP=http://127.0.0.1:43295 cargo test -p webjit-jit --release --test browser cross_host_platform_program -- --ignored --nocapture --test-threads=1
```

Actual test output, including emitted signatures, destination programs, counts
and complete sample rows:

```text
running 2 tests
test mediawiki_cross_host_platform_program ... compile_host=https://en.wikipedia.org platform=mediawiki confidence=100 signatures=["list_php(action: str, format: str, list: str, srlimit: int, srsearch: str) -> list[ListPhpRow]"]
target_host=https://www.mediawiki.org platform=mediawiki confidence=100 program=rows = site.list_php('query', 'json', 'search', 3, 'Rust')
assert len(rows) > 0
done(str({'row_count':len(rows), 'sample':rows[0]}))
target_host=https://www.mediawiki.org status=Done result={'row_count': 3, 'sample': {'ns': 0, 'title': 'Wikimedia Hackathon 2018/Intro to Rust', 'pageid': 782830, 'size': 2034, 'wordcount': 253, 'snippet': 'I (Tobias1984 (talk)) have been using <span class="searchmatch">Rust</span> for 1/2 a year now and would like to show other new Rustanceans how to get up and running. The introduction', 'timestamp': '2019-02-27T12:28:01Z'}} reason=
ok
test wordpress_cross_host_platform_program ... compile_host=https://wptavern.com platform=wordpress confidence=100 signatures=["search_per_page_search(size: int, search: str) -> list[SearchPerPageSearchRow]"]
target_host=https://ma.tt platform=wordpress confidence=100 program=rows = site.search_per_page_search(3, 'wordpress')
assert len(rows) > 0
done(str({'row_count':len(rows), 'sample':rows[0]}))
target_host=https://ma.tt status=Done result={'row_count': 3, 'sample': {'id': 151433, 'title': 'WordPress Everywhere', 'url': 'https://ma.tt/2026/03/wordpress-everywhere/', 'type': 'post', 'subtype': 'post', '_links_self': [{'embeddable': True, 'href': 'https://ma.tt/wp-json/wp/v2/posts/151433', 'targetHints': {'allow': ['GET']}}], '_links_about': [{'href': 'https://ma.tt/wp-json/wp/v2/types/post'}], '_links_collection': [{'href': 'https://ma.tt/wp-json/wp/v2/search'}]}} reason=
ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 3.46s

```

Final repository checks (all exit 0):

| Command | Result |
| --- | --- |
| `cargo build --release` | Passed |
| `cargo test --workspace --release` | 167 passed, 0 failed, 11 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all` | Passed |
| `cargo fmt --all --check` | Passed |
| `git diff --check` | Passed |
