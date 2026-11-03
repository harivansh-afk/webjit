```python
list_content() -> list[ListContentRow]
```
List content from GET /us.
Returns ListContentRow rows:
  title (str | None; raw title): 'Save, Publish & Share Recipes with Home Cooks Worldwide - Cookpad'
  headings (list | None; raw headings): ['Popular Ingredients', 'Popular Dishes', 'Trending Keywords', 'Premium', 'Top Cooksnapped Recipes', 'Top Viewed Recipes']
  links (list | None; raw links): [{'text': 'Quick & Easy', 'href': 'https://cookpad.com/eng/search/Quick%20&%20Easy'}, {'text': 'DINNERS', 'href': 'https://cookpad.com/eng/search/DINNERS'}, {'text': 'Stew', 'href': 'https://cookpad.com/eng/search/Stew'}, {'text': 'Slow Cooker Main Dishes', 'href': 'https://cookpad.com/eng/search/Sl
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Recipes that have more than 5 Cooksnaps', 'The most viewed recipes, updated every day', 'Quick & Easy DINNERS Stew Slow Cooker Main Dishes Popular Ingredients Updated February 18, 2026 10:18 Filet Mignon Scallops Lobster Tails Salmon Quinoa Lentils Brown Rice Asparagus Popular Dishes Updated Febru
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://cookpad.com/us', 'mark_ms': 110.95, 'target_id': '7596A33F290707C692F7B940F4BDE1AA'}]

```python
search_titles(event: str, position: int, ref: str) -> list[SearchTitlesRow]
```
Search titles from GET /eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts?event={event}&position={position}&ref={ref}.
event: other (query event); example 'search.trending_keywords'
position: query (query position); example '1'
ref: query (query ref); example 'search_top'
Returns SearchTitlesRow rows:
  title (str | None; raw title): 'Gluten Free Chocolate Chip Cookies Without Nuts Home Recipes - Cookpad'
  headings (list | None; raw headings): ['Gluten Free & Vegan Chocolate Chip Cookies', 'Cookie Dough Bars GF', 'Blueberry White Chocolate Cookies GF', 'Vegan Gluten free Chocolate Chip Cookie', 'Ali’s Gluten-Free, Dairy-Free Chocolate Chip Coconut Rum Cookies', 'Gluten-Free Chocolate Chip Cookies', 'Oatmeal cookies', 'Banana Oatmeal Break
  links (list | None; raw links): [{'text': 'New', 'href': 'https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts'}, {'text': 'Ranking', 'href': 'https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts?order=popularity'}, {'text': 'Gluten Free & Vegan Chocolate Chip
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['New', 'Ranking', 'Gluten Free & Vegan Chocolate Chip Cookies Save this recipe to come back to it later. + 2 TBSP oat flour • + 2 TBSP brown rice flour • + 2 TBSP tapioca starch • cane sugar • brown sugar • chocolate chips • ground golden flaxseeds • baking powder • baking soda • sea salt • xanthan
Observed UI action: [{'kind': 'click', 'target': 'SPAN gluten-free chocolate chip cookies without nuts', 'page_url': 'https://cookpad.com/us', 'index': 4, 'mark_ms': 8657.55, 'target_id': '7596A33F290707C692F7B940F4BDE1AA'}]
