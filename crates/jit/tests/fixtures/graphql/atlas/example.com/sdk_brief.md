search(q: str) -> list[SearchRow]
Search content from POST /graphql.
q: query (body q); example '123'
Returns SearchRow rows:
  name (str | None; raw name): 'Book'
  cost (float | None; raw cost): 12.5
  meta_sku (str | None; raw meta.sku): 'a'
Observed UI action: ['{"kind": "search"}']