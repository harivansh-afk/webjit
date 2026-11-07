# Cohort provenance

The frozen task definitions and expected substrings are in `manifest.json`.
Every task records the source task/census ID, root and whether preparation is
measured. Census evidence is `../census/sites.jsonl`, collected 2026-11-06;
all selected census records have `load_status: loaded`. This describes site
selection, not a guarantee that a fresh session avoids a challenge.

Five tasks extend existing questions (`wiki-search`, `pypi`, `mdn-parameters`,
`books-next`, `books-category`); five add new questions on census-visited hosts.
The new GitHub, HN and docs.rs questions exercise platform/API-bearing hosts;
new quote and poetry questions exercise explicit filtering/category traversal.
There are ten tasks, eight unique hosts, six preparation tasks, no login or
user-account state, and no live changing counts in the answer checks.

Expected values were checked before completing the matrix against these public
pages (2026-11-07):

- [Rust introduction](https://en.wikipedia.org/wiki/Rust_(programming_language)):
  language focus properties.
- [Pinned HTTPX release](https://pypi.org/project/httpx/0.28.1/): version/date.
- [MDN flatMap parameters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/flatMap):
  exact method and callback parameter names.
- [In Her Wake](https://books.toscrape.com/catalogue/in-her-wake_980/index.html):
  title, price and UPC; `books-next` supplies the catalogue-page route.
- [It's Only the Himalayas](https://books.toscrape.com/catalogue/its-only-the-himalayas_981/index.html):
  title, price and UPC; `books-category` supplies the Travel count.
- [CPython v3.12.0](https://github.com/python/cpython/releases/tag/v3.12.0):
  pinned tag, short commit hash and signer account.
- [Archived HN item](https://news.ycombinator.com/item?id=8863):
  story and BrandonM's comment identifying curlftpfs.
- [itoa Buffer 1.0.15](https://docs.rs/itoa/1.0.15/itoa/struct.Buffer.html):
  version, method names and the documented example's output string.
- [Inspirational quote filter](https://quotes.toscrape.com/tag/inspirational/)
  and [author biography](https://quotes.toscrape.com/author/Albert-Einstein/):
  first author, birth date and birthplace.
- [A Light in the Attic](https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html):
  price, UPC and available copies.

`expect` values are not appended to the agent prompt. Task goals require the
intermediate pages/filter, but the inherited substring judge only checks the
final answer and runner execution/isolation status. It cannot prove that each
transition occurred. API recovery is visible in transcripts. No independent
model judge, action-evidence score or CAPTCHA exclusions are used here.
