detail_article() -> list[DetailArticleRow]
Detail article from GET /article.
Returns DetailArticleRow rows:
  title (str | None; raw title): 'Fever'
  headings (list | None; raw headings): ['Symptoms']
  links (list | None; raw links): [{'text': 'Causes', 'href': 'https://example.com/causes'}]
  tables (list | None; raw tables): [[['23kg', '23kg']]]
  text_blocks (list | None; raw text_blocks): ['Chills', 'Symptoms Chills Causes 23kg']
Observed UI action: ['{"kind": "search"}']