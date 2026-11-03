```python
list_content() -> list[ListContentRow]
```
List content from GET /.
Returns ListContentRow rows:
  title (str | None; raw title): 'Allrecipes | Recipes, How-Tos, Videos and More'
  headings (list | None; raw headings): ['The Latest', 'Trending Now on Allrecipes', 'Fall Favorites', 'Home of the Home Cook', 'Our People', "Nicole's Perfect Bite", 'Seasonal Picks']
  links (list | None; raw links): [{'text': "America's #1 Trusted Recipe Resource since 1997", 'href': 'https://www.allrecipes.com/about-us-6648102'}, {'text': '51K Original Recipes', 'href': 'https://www.allrecipes.com/recipes-a-z-6735880'}, {'text': '7M+ Ratings & Reviews', 'href': 'https://www.allrecipes.com/about-us-6648102/#toc
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Sausage, Peppers, Onions, and Potato Bake 1,780 Ratings 1 hr Cozy Dinner Save Recipe " This a great way [to make] an old-time favorite. This time we used hot Italian sausage. Crisp, well-chilled Prosecco, crusty bread, and what a meal! " — Ray View Recipe Save Recipe', '" This a great way [to make
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.allrecipes.com/', 'mark_ms': 105.39, 'target_id': '464F5FE655C4E91B966895FD14738A67'}]

```python
detail_recipe(recipe_id: int) -> list[DetailRecipeRow]
```
Detail recipe from GET /recipe/{path_2}/janets-rich-banana-bread/.
recipe_id: id (path path_2); example '17066'
Returns DetailRecipeRow rows:
  title (str | None; raw title): "Janet's Rich Banana Bread Recipe"
  headings (list | None; raw headings): ["Janet's Rich Banana Bread", 'Moist Banana Bread Ingredients', 'What Makes This Banana Bread Moist?', 'How to Store Moist Banana Bread', 'Can I Freeze Banana Bread?', 'Allrecipes Community Tips and Praise', 'Ingredients', 'Directions', 'Nutrition Facts (per serving)', 'Most-Saved Recipes Like This'
  links (list | None; raw links): [{'text': 'Quick Bread Recipes', 'href': 'https://www.allrecipes.com/recipes/360/bread/quick-bread/'}, {'text': 'Fruit Bread Recipes', 'href': 'https://www.allrecipes.com/recipes/359/bread/quick-bread/fruit-bread/'}, {'text': 'Banana Bread', 'href': 'https://www.allrecipes.com/recipes/343/bread/quic
  tables (list | None; raw tables): [[['291', 'Calories'], ['16g', 'Fat'], ['36g', 'Carbs'], ['3g', 'Protein']], [['Nutrition Facts', 'Nutrition Facts'], ['Servings Per Recipe 10', 'Servings Per Recipe 10'], ['Calories 291', 'Calories 291'], ['% Daily Value *', '% Daily Value *'], ['Total Carbohydrate 36g', '13%'], ['Dietary Fiber 1g'
  text_blocks (list | None; raw text_blocks): ['Quick Bread Recipes', 'Fruit Bread Recipes', 'Banana Bread', 'Banana Nut Bread Recipes', "This moist banana bread is the best I've ever tasted. It's also very easy to make!", 'Looking for a moist banana bread recipe that never fails? Your friends and family will ask for this never-dry banana bread
Observed UI action: [{'index': 350, 'kind': 'navigate', 'target': 'https://www.allrecipes.com/recipe/17066/janets-rich-banana-bread/', 'mark_ms': 21879.98, 'target_id': '464F5FE655C4E91B966895FD14738A67'}]

```python
other_content(a: int, p_async: int, coppa: int, fp: int, gdpr: int, gdpr_consent: str, gpp: str, gpp_sid: str, kdntuid: int, mpc: int, np: int, p: int, ptask: str, rnd: int, rp: int, s: int, sec: int, spug: int, us_privacy: str) -> list[OtherContentRow]
```
Other content from GET /AdServer/PugMaster?a={a}&async={async}&coppa={coppa}&fp={fp}&gdpr={gdpr}&gdpr_consent={gdpr_consent}&gpp={gpp}&gpp_sid={gpp_sid}&kdntuid={kdntuid}&mpc={mpc}&np={np}&p={p}&ptask={ptask}&rnd={rnd}&rp={rp}&s={s}&sec={sec}&spug={spug}&us_privacy={us_privacy}.
a: query (query a); example '0'
p_async: query (query async); example '1'
coppa: query (query coppa); example '0'
fp: query (query fp); example '0'
gdpr: query (query gdpr); example '0'
gdpr_consent: query (query gdpr_consent); example ''
gpp: query (query gpp); example ''
gpp_sid: query (query gpp_sid); example ''
kdntuid: query (query kdntuid); example '1'
mpc: query (query mpc); example '0'
np: query (query np); example '0'
p: query (query p); example '156011'
ptask: other (query ptask); example 'ALL'
rnd: query (query rnd); example '64279153'
rp: other (query rp); example '0'
s: other (query s); example '165626'
sec: other (query sec); example '1'
spug: other (query spug); example '1'
us_privacy: query (query us_privacy); example ''
Returns OtherContentRow rows:
  value (str; raw $): "PubMatic.loadAsyncImagePixel('https://pixel.tapad.com/idsync/ex/receive?partner_id=3371&partner_device_id=A2E1A5B3-BB7C-47DE-9D7C-44BA73EC921A');PubMatic.loadAsyncImagePixel('https://dis.criteo.com/dis/usersync.aspx?r=3&p=4&cp=pubmaticUS&cu=1&gdpr=0&gdpr_consent=&us_privacy=&gpp=&gpp_sid=&url=https
Observed UI action: unavailable (page traffic).

```python
search_recipes(q: str) -> list[SearchRecipesRow]
```
Search recipes from GET /search?q={q}.
q: filter (query q); example 'banana bread'
Returns SearchRecipesRow rows:
  title (str | None; raw title): '[banana bread] Results from Allrecipes'
  headings (list | None; raw headings): ['Search Results For']
  links (list | None; raw links): [{'text': "Janet's Rich Banana Bread 10,846 Ratings", 'href': 'https://www.allrecipes.com/recipe/17066/janets-rich-banana-bread/'}, {'text': 'Best Ever Banana Bread 2,466 Ratings', 'href': 'https://www.allrecipes.com/recipe/15747/best-ever-banana-bread/'}, {'text': 'Almond Flour Banana Bread 180 Rat
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['1', '2', '3', '4', '5', 'Next', "Search Results For Search the site GO Please fill out this field. Janet's Rich Banana Bread 10,846 Ratings Best Ever Banana Bread 2,466 Ratings Almond Flour Banana Bread 180 Ratings The Best Banana Bread 1,809 Ratings Sarah’s Banana Bread Muffins 1,073 Ratings Joy'
Observed UI action: [{'index': 328, 'kind': 'navigate', 'target': 'https://www.allrecipes.com/search?q=banana+bread', 'mark_ms': 15306.49, 'target_id': '464F5FE655C4E91B966895FD14738A67'}]

```python
list_playlists(playlist_id: str, playlist_id_: str) -> list[ListPlaylistsRow]
```
List playlists from GET /v2/playlists/ZBQZ5egR?recommendations_playlist_id={recommendations_playlist_id}&related_media_id={related_media_id}.
playlist_id: id (query recommendations_playlist_id); example 'ZBQZ5egR'
playlist_id_: id (query related_media_id); example 'L7A7HWGg'
Returns ListPlaylistsRow rows:
  title (str | None; raw title): 'Big Batch Apple Cider'
  id (str | None; raw mediaid): 'WB3Z2l4m'
  url (str | None; raw link): 'https://cdn.jwplayer.com/previews/WB3Z2l4m'
  url_2 (str | None; raw image): 'https://cdn.jwplayer.com/v2/media/WB3Z2l4m/poster.jpg?width=720'
  url_3 (list | None; raw images): [{'src': 'https://cdn.jwplayer.com/v2/media/WB3Z2l4m/poster.jpg?width=320', 'width': 320, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/WB3Z2l4m/poster.jpg?width=480', 'width': 480, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/WB3Z2l4m/poster.jpg?width=640', 
  id_2 (str | None; raw feedid): 'ZBQZ5egR'
  id_3 (str | None; raw siteid): 'nw4CKjfZ'
  count (int | None; raw duration): 44
  content_source_type (str | None; raw content_source_type): 'file'
  date (int | None; raw pubdate): 1790628143
  date_2 (int | None; raw updated): 1790628247
  description (str | None; raw description): 'You would never think apples and tequila would go together until you tried this refreshing fall cocktail recipe! In this video, Nicole shows you how to make big batch apple cider margaritas with autumn-appropriate ingredients like cinnamon sticks and maple syrup. The combination of tequila, apple c
  tags (str | None; raw tags): 'Big Batch Apple Cider Margaritas,How to Make Big Batch Apple Cider Margaritas,Apple Cider Margaritas,Apple Cider Margaritas Recipe,How to Make Apple Cider Margaritas,Fall Margaritas,Autumn Margaritas,Cocktail,Cocktail Recipe,Mixed Drink,Drink,Alcohol,Tequila,Apple Cider,Fall Recipe,Fall Drink Recip
  url_4 (str | None; raw recommendations): 'https://cdn.jwplayer.com/v2/playlists/ZBQZ5egR?related_media_id=WB3Z2l4m'
  url_5 (list | None; raw sources): [{'file': 'https://cdn.jwplayer.com/manifests/WB3Z2l4m.m3u8', 'type': 'application/vnd.apple.mpegurl'}, {'file': 'https://cdn.jwplayer.com/videos/WB3Z2l4m-7uK69qX5.mp4', 'type': 'video/mp4', 'height': 180, 'width': 320, 'label': '180p', 'bitrate': 253004, 'filesize': 1391524, 'framerate': 30.0}, {'f
  tracks (list | None; raw tracks): [{'file': 'https://cdn.jwplayer.com/tracks/pPajeLZJ.srt', 'kind': 'captions', 'label': 'English', 'language': 'en'}, {'file': 'https://cdn.jwplayer.com/strips/WB3Z2l4m-120.vtt', 'kind': 'thumbnails'}]
  jwpseg (list | None; raw jwpseg): ['53030259', '53030048', '53020021', '53020018', '53010220', '53010216', '53010211', '53010210', '52060034', '52060033', '52060032', '52060031', '52060030', '52060029', '52060027', '52060026', '52060025', '52060019', '52060016', '52060001', '52040001', '52030001', '52010222', '52010216', '52010211',
  cta (str | None; raw cta): ''
  id_4 (str | None; raw docid): '12146098'
  price (str | None; raw economics): 'AD_SUPPORTED'
  franchise (str | None; raw franchise): "Get Cookin'"
  url_6 (str | None; raw jira_video_url): './temp-video-AR_TPV_BigBatchAppleCiderMargaritas.mp4'
  id_5 (str | None; raw jiraid): 'undefined'
  playlistTags (str | None; raw playlistTags): 'Margaritas,Fall Main Dishes,Fall Recipes'
  sentiment (str | None; raw sentiment): ''
  syndicate (str | None; raw syndicate): '0'
  url_7 (str | None; raw content_url): 'https://www.allrecipes.com/big-batch-apple-cider-12146098'
  url_8 (str | None; raw jira_thumbnail_url): 'nw4CKjfZ/WB3Z2l4m/screenshot-2026-09-28-at-30804pm.png'
  id_6 (str | None; raw legacyBCId): None
  originalName (str | None; raw originalName): None
  audio_descriptions (str | None; raw audio_descriptions): None
  description_2 (str | None; raw channeldescription1): None
  comments (str | None; raw comments): None
  date_3 (str | None; raw livedate): None
  community_supported_agriculture (str | None; raw community_supported_agriculture): None
  native_player (str | None; raw native_player): None
  amazon_featured_asin (str | None; raw amazon_featured_asin): None
  videomatic_id (str | None; raw videomatic_id): None
  media_file_storage_state (str | None; raw media_file_storage_state): None
  id_7 (str | None; raw node_video_id): None
  id_8 (str | None; raw node_video_id_test): None
  poster_file_storage_state (str | None; raw poster_file_storage_state): None
  poster_file_storage_state_test (str | None; raw poster_file_storage_state_test): None
  media_file_storage_state_test (str | None; raw media_file_storage_state_test): None
  id_9 (str | None; raw extended_ad_id): None
  description_3 (str | None; raw shortDescription): None
  description_4 (str | None; raw bcov_long_description): None
  url_9 (str | None; raw linkUrl): None
  url_10 (str | None; raw linkText): None
  date_4 (str | None; raw updated_at): None
  delivery_type (str | None; raw delivery_type): None
  updated_by_type (str | None; raw updated_by_type): None
  id_10 (str | None; raw updated_by_id): None
  date_5 (str | None; raw updated_by_email): None
  created_by_type (str | None; raw created_by_type): None
  id_11 (str | None; raw created_by_id): None
  created_by_email (str | None; raw created_by_email): None
  playlistLockoffType (str | None; raw playlistLockoffType): None
  playlistLockoffTag (str | None; raw playlistLockoffTag): None
Observed UI action: [{'index': 362, 'kind': 'navigate', 'target': 'https://aim-tag.hcn.health/iframe.html?client-origin=https%3A%2F%2Fwww.allrecipes.com&pageview-id=cc0b35b0-d7c2-11f1-b788-6de445fdc5bc&session=%7B%22id%22%3A%22bf8b9820-d7c2-11f1-8046-f3bc82e21a82%22%2C%22timestamp%22%3A1793736686000%2C%22lastUpdate%22%3A1793736701000%7D&stps=%7B%22clientWindowNameStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientCookieStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientLocalStorageStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientSessionStorageStore%22%3A%22bf829770-d7c2

```python
detail_media() -> list[DetailMediaRow]
```
Detail media from GET /v2/media/L7A7HWGg.
Returns DetailMediaRow rows:
  title (str | None; raw title): "Janet's Rich Banana Bread"
  id (str | None; raw mediaid): 'L7A7HWGg'
  url (str | None; raw link): 'http://allrecipes.com/recipe/janets-rich-banana-bread/detail.aspx?src=PL_RelatedRecipe'
  url_2 (str | None; raw image): 'https://cdn.jwplayer.com/v2/media/L7A7HWGg/poster.jpg?width=720'
  images (list | None; raw images): [{'src': 'https://cdn.jwplayer.com/v2/media/L7A7HWGg/poster.jpg?width=320', 'width': 320, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/L7A7HWGg/poster.jpg?width=480', 'width': 480, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/L7A7HWGg/poster.jpg?width=640', 
  id_2 (str | None; raw siteid): 'nw4CKjfZ'
  count (int | None; raw duration): 205
  content_source_type (str | None; raw content_source_type): 'file'
  date (int | None; raw pubdate): 1727879890
  date_2 (int | None; raw updated): 1727880003
  description (str | None; raw description): 'AR0273'
  tags (str | None; raw tags): 'ramp,rim'
  url_3 (list | None; raw sources): [{'file': 'https://cdn.jwplayer.com/manifests/L7A7HWGg.m3u8', 'type': 'application/vnd.apple.mpegurl'}, {'file': 'https://cdn.jwplayer.com/videos/L7A7HWGg-7uK69qX5.mp4', 'type': 'video/mp4', 'height': 180, 'width': 320, 'label': '180p', 'bitrate': 372911, 'filesize': 9555845, 'framerate': 24.0}, {'f
  tracks (list | None; raw tracks): [{'file': 'https://cdn.jwplayer.com/tracks/z3EIa0dh.vtt', 'kind': 'captions', 'label': 'English', 'language': 'en'}, {'file': 'https://cdn.jwplayer.com/strips/L7A7HWGg-120.vtt', 'kind': 'thumbnails'}]
  id_3 (list | None; raw jwpseg): ['53010403', '53010400', '53010217', '53010210', '52040001', '52030002', '52020041', '52020020', '52020005', '52020002', '52010217', '52010216', '52010214', '52010210', '20010279', '20010274', '20010221', '20010217', '20010216', '20010210', '18050001', '18040008', '18040005', '18040002', '18030061',
  id_4 (str | None; raw legacyBCId): '1699356980001'
  originalName (str | None; raw originalName): '1033249144001_1699383216001_AR-0273-JNTBANBRD-R1.mp4'
  description_2 (str | None; raw audio_descriptions): 'yes'
  syndicate (str | None; raw syndicate): '0'
  id_5 (str | None; raw videomatic_id): '1027'
  franchise (str | None; raw franchise): 'Recipes in Motion'
  channeldescription1 (str | None; raw channeldescription1): ''
  comments (str | None; raw comments): ''
  date_3 (str | None; raw livedate): ''
  community_supported_agriculture (str | None; raw community_supported_agriculture): ''
  native_player (str | None; raw native_player): ''
  amazon_featured_asin (str | None; raw amazon_featured_asin): ''
  media_file_storage_state (str | None; raw media_file_storage_state): ''
  id_6 (str | None; raw node_video_id): ''
  id_7 (str | None; raw node_video_id_test): ''
  poster_file_storage_state (str | None; raw poster_file_storage_state): ''
  poster_file_storage_state_test (str | None; raw poster_file_storage_state_test): ''
  media_file_storage_state_test (str | None; raw media_file_storage_state_test): ''
  id_8 (str | None; raw extended_ad_id): ''
  description_3 (str | None; raw shortDescription): 'See how to make super-moist banana bread.'
  description_4 (str | None; raw bcov_long_description): 'AR0273'
  url_4 (str | None; raw linkUrl): 'http://allrecipes.com/recipe/janets-rich-banana-bread/detail.aspx?src=PL_RelatedRecipe'
  description_5 (str | None; raw linkText): "Get the recipe for Janet's Rich Banana Bread."
  date_4 (str | None; raw updated_at): '2021-03-03T00:34:15.928Z'
  delivery_type (str | None; raw delivery_type): 'dynamic_origin'
  updated_by_type (str | None; raw updated_by_type): 'internal'
  created_by_type (str | None; raw created_by_type): 'unknown'
  economics (str | None; raw economics): 'AD_SUPPORTED'
  playlistLockoffType (str | None; raw playlistLockoffType): 'None'
  playlistLockoffTag (str | None; raw playlistLockoffTag): ''
  cta (str | None; raw cta): ''
  id_9 (str | None; raw docid): '6546175'
  id_10 (str | None; raw jiraid): 'VIDPUB-14443'
  rating (str | None; raw sentiment): ''
  url_5 (str | None; raw jira_thumbnail_url): 'https://dotdash.atlassian.net/rest/api/2/attachment/content/1040512'
Observed UI action: [{'index': 362, 'kind': 'navigate', 'target': 'https://aim-tag.hcn.health/iframe.html?client-origin=https%3A%2F%2Fwww.allrecipes.com&pageview-id=cc0b35b0-d7c2-11f1-b788-6de445fdc5bc&session=%7B%22id%22%3A%22bf8b9820-d7c2-11f1-8046-f3bc82e21a82%22%2C%22timestamp%22%3A1793736686000%2C%22lastUpdate%22%3A1793736701000%7D&stps=%7B%22clientWindowNameStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientCookieStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientLocalStorageStore%22%3A%22bf829770-d7c2-11f1-8430-13750d1a6023%22%2C%22clientSessionStorageStore%22%3A%22bf829770-d7c2
