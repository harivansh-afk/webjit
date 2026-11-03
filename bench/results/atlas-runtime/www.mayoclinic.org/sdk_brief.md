```python
search_results(q: str) -> list[SearchResultsRow]
```
Search results from GET /diseases-conditions/search-results?q={q}.
q: query (query q); example 'fever'
Returns SearchResultsRow rows:
  title (str | None; raw title): 'Search Results - Mayo Clinic'
  headings (list | None; raw headings): ['Diseases & Conditions', 'Find diseases & conditions by first letter', 'From research to reality, faster']
  links (list | None; raw links): [{'text': 'Home', 'href': 'https://www.mayoclinic.org/'}, {'text': 'Diseases & Conditions', 'href': 'https://www.mayoclinic.org/diseases-conditions'}, {'text': 'Skip this Section', 'href': 'https://www.mayoclinic.org/diseases-conditions/search-results?q=fever#cmp-skip-alphabet-facet'}, {'text': 'A',
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Home', 'Diseases & Conditions', 'Easy-to-understand answers about diseases and conditions', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '#', 'Your generosity fuels discoveries that move innovative treatments into care
Observed UI action: [{'index': 10, 'kind': 'navigate', 'target': 'https://www.mayoclinic.org/diseases-conditions/search-results?q=fever', 'mark_ms': 4237.83, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}, {'kind': 'change', 'target': 'INPUT combobox', 'page_url': 'https://www.mayoclinic.org/', 'index': 11, 'mark_ms': 4238.92, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}]

```python
detail_symptoms_causes() -> list[DetailSymptomsCausesRow]
```
Detail symptoms causes from GET /diseases-conditions/fever/symptoms-causes/syc-20352759.
Returns DetailSymptomsCausesRow rows:
  title (str | None; raw title): 'Fever - Symptoms and causes - Mayo Clinic'
  headings (list | None; raw headings): ['Fever Symptoms and causes', 'Overview', 'Symptoms', 'Taking a temperature', 'When to see a doctor', 'Infants and toddlers', 'Children', 'Adults', 'Causes', 'Risk factors', 'From Mayo Clinic to your inbox', 'Complications', 'Prevention', 'Advertising & Sponsorship', 'Mayo Clinic Press', 'From resea
  links (list | None; raw links): [{'text': 'Home', 'href': 'https://www.mayoclinic.org/'}, {'text': 'Diseases & Conditions', 'href': 'https://www.mayoclinic.org/diseases-conditions'}, {'text': 'Fever', 'href': 'https://www.mayoclinic.org/diseases-conditions/fever/symptoms-causes/syc-20352759'}, {'text': 'By Mayo Clinic Staff', 'hre
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Home', 'Diseases & Conditions', 'Fever', 'Symptoms and causes', "A fever is a temporary rise in body temperature. It's one part of an overall response from the body's immune system. A fever is usually caused by an infection.", "For most children and adults, a fever may be uncomfortable. But it usu
Observed UI action: [{'index': 13, 'kind': 'navigate', 'target': 'https://www.mayoclinic.org/diseases-conditions/fever/symptoms-causes/syc-20352759', 'mark_ms': 6862.57, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}, {'index': 13, 'kind': 'navigate', 'target': 'https://www.mayoclinic.org/diseases-conditions/fever/symptoms-causes/syc-20352759', 'mark_ms': 6862.57, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}]

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): "The world's best hospital - Mayo Clinic"
  headings (list | None; raw headings): ['Transforming your care', 'Find diseases & conditions by first letter', 'Healing starts here', 'World-class care for global patients', 'Locations', 'Mayo Clinic in Arizona', 'Mayo Clinic in Florida', 'Mayo Clinic in Minnesota', 'Mayo Clinic Health System', 'Mayo Clinic Healthcare', 'Featured care a
  links (list | None; raw links): [{'text': 'Learn how we drive innovation', 'href': 'https://www.mayoclinic.org/change-every-future'}, {'text': 'Request appointment', 'href': 'https://www.mayoclinic.org/appointments'}, {'text': 'Skip this Section', 'href': 'https://www.mayoclinic.org/#cmp-skip-alphabet-facet'}, {'text': 'A', 'href'
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '#', 'The right answers the first time', 'Effective treatment depends on getting the right diagnosis. Our experts diagnose and treat the toughest medical challenges.', "The w
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.mayoclinic.org/', 'mark_ms': 60.47, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}, {'index': 1, 'kind': 'navigate', 'target': 'https://www.mayoclinic.org/', 'mark_ms': 60.47, 'target_id': '8B0A8A13EBFD7BBC166A4EB3D8D21E4F'}]
