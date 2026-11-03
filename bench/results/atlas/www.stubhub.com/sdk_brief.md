```python
detail_grouping(grouping_id: int) -> list[DetailGroupingRow]
```
Detail grouping from GET /absinthe-tickets/grouping/{path_3}.
grouping_id: id (path path_3); example '405121'
Returns DetailGroupingRow rows:
  title (str | None; raw title): 'Absinthe Tickets - StubHub'
  headings (list | None; raw headings): []
  links (list | None; raw links): []
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): []
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.stubhub.com/absinthe-tickets/grouping/405121', 'mark_ms': 29246.4, 'target_id': '3DC27A87A864DC9409A08D62322F4939'}]

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'Buy sports, concert and theater tickets on StubHub!'
  headings (list | None; raw headings): []
  links (list | None; raw links): []
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): []
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.stubhub.com/', 'mark_ms': 91.93, 'target_id': '3DC27A87A864DC9409A08D62322F4939'}]
