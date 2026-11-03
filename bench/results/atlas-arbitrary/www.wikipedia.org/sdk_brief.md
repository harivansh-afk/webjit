```python
detail_wiki() -> list[DetailWikiRow]
```
Detail wiki from GET /wiki/Lisbon.
Returns DetailWikiRow rows:
  title (str | None; raw title): 'Lisbon - Wikipedia'
  headings (list | None; raw headings): ['Etymology', 'History', 'Origins', 'Roman era', 'Middle Ages', 'Early Modern', 'Modern era', 'Contemporary', 'Geography', 'Physical geography', 'Climate', 'Freguesias', 'Neighbourhoods', 'Alcântara', 'Alfama', 'Mouraria', 'Bairro Alto', 'Baixa', 'Beato', 'Belém', 'Chiado', 'Estrela', 'Parque das Na
  links (list | None; raw links): [{'text': 'Coordinates', 'href': 'https://en.wikipedia.org/wiki/Geographic_coordinate_system'}, {'text': '38°43′31″N 09°09′00″W \ufeff / \ufeff 38.72528°N 9.15000°W \ufeff / 38.72528; -9.15000', 'href': 'https://geohack.toolforge.org/geohack.php?pagename=Lisbon&params=38_43_31_N_09_09_00_W_type:city
  tables (list | None; raw tables): [[['Lisbon Lisboa ( Portuguese )', 'Lisbon Lisboa ( Portuguese )'], ['Capital city and municipality', 'Capital city and municipality'], ['View of the Tagus riverfront and Alfama Belém Tower Rua Augusta Arch Lisbon Cathedral Chiado Campo Pequeno Vasco da Gama Tower (left) in the Parque das Nações wit
  text_blocks (list | None; raw text_blocks): ['Lisbon ( / ˈ l ɪ z b ən / ⓘ LIZ -bən ; Portuguese : Lisboa [ liʒˈβoɐ ] ⓘ ) [ 3 ] is the capital and most populous city of Portugal , with an estimated population of 658,236 as of 2025, within its administrative limits [ 1 ] [ 4 ] and 3,353,000 within the metropolis , as of 2025. [ 1 ] The city lie
Observed UI action: [{'index': 15, 'kind': 'navigate', 'target': 'https://en.wikipedia.org/wiki/Lisbon', 'mark_ms': 3137.22, 'target_id': 'DBCA60CC47AF5854298E565790D36AF8'}]

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'Wikipedia'
  headings (list | None; raw headings): ['Wikipedia The Free Encyclopedia', 'The internet we were promised', 'The internet we were promised']
  links (list | None; raw links): [{'text': 'Donate now', 'href': 'https://www.wikipedia.org/'}, {'text': 'I already donated', 'href': 'https://www.wikipedia.org/'}, {'text': 'donor privacy policy', 'href': 'https://foundation.wikimedia.org/wiki/Special:MyLanguage/Policy:Donor_privacy_policy?uselang=en'}, {'text': 'Wikimedia Foundat
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['An important update for readers in the United States .', "You deserve an explanation, so please don't skip this 1-minute read. This year, Wikipedia has had fewer visitors and fewer new supporters, so your visit today means a lot. We hope that Wikipedia's given you at least $2.75 of knowledge recen
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.wikipedia.org/', 'mark_ms': 25.25, 'target_id': 'DBCA60CC47AF5854298E565790D36AF8'}]
