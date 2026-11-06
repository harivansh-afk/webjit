list_cursor_size(token: str, size: int) -> list[ListCursorSizeRow]
List cursor size from GET /api?cursor={cursor}&size={size}.
token: token (query cursor); example ''
size: size (query size); example '1'
Returns ListCursorSizeRow rows:
  name (str | None; raw name): 'A'
Observed UI action: ['{"kind": "search"}']