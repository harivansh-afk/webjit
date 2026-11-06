search_items(item_id: int, page: int, q: str) -> list[SearchItemsRow]
Search items from GET /api/items/{path_3}?page={page}&q={q}.
item_id: id (path path_3); example '123'
page: page (query page); example '1'
q: query (query q); example 'book'
Returns SearchItemsRow rows:
  name (str | None; raw name): 'Book'
  cost (None | float; raw cost): 12.5
  meta_sku (str | None; raw meta.sku): 'a'
Observed UI action: ['{"kind": "search"}']