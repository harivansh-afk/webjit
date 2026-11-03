```python
list_content() -> list[ListContentRow]
```
List content from GET /.
Returns ListContentRow rows:
  title (str | None; raw title): 'Hacker News'
  headings (list | None; raw headings): []
  links (list | None; raw links): [{'text': 'Hacker News', 'href': 'https://news.ycombinator.com/news'}, {'text': 'new', 'href': 'https://news.ycombinator.com/newest'}, {'text': 'past', 'href': 'https://news.ycombinator.com/front'}, {'text': 'comments', 'href': 'https://news.ycombinator.com/newcomments'}, {'text': 'ask', 'href': 'ht
  tables (list | None; raw tables): [[['Hacker News new | past | comments | ask | show | jobs | submit login', '', 'Hacker News new | past | comments | ask | show | jobs | submit', 'login', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', '', ''
  text_blocks (list | None; raw text_blocks): ["Hacker News new | past | comments | ask | show | jobs | submit login 1. Postman silently auto-installs AI plugins and attempts to share all API data ( github.com/postmanlabs ) 662 points by sidgarimella 2 hours ago | hide | 211 comments 2. Qwen 3.8 27B on my laptop can interpret model weights, too
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://news.ycombinator.com/', 'mark_ms': 35.99, 'target_id': '691D7CE21D1BBD44EE5BB7B6819DBD24'}, {'index': 2, 'kind': 'navigate', 'target': 'https://news.ycombinator.com/', 'mark_ms': 6521.29, 'target_id': '691D7CE21D1BBD44EE5BB7B6819DBD24'}]
