```python
list_content() -> list[ListContentRow]
```
List content from GET /en.
Returns ListContentRow rows:
  title (str | None; raw title): 'The Weather Network: Weather forecasts, maps, news and videos'
  headings (list | None; raw headings): ['Accurate weather forecasts at your fingertips', "It's Tuesday, November 3rd", 'Weather and science news with expert analysis', 'Radar Map', 'Explore local weather in Canada']
  links (list | None; raw links): [{'text': 'See all maps', 'href': 'https://www.theweathernetwork.com/en/maps/radar?lat=45.50669827&lng=-73.55561373&zoom=7'}, {'text': 'Vancouver', 'href': 'https://www.theweathernetwork.com/en/city/ca/british-columbia/vancouver/current'}, {'text': 'Surrey', 'href': 'https://www.theweathernetwork.co
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Vancouver', 'Surrey', 'Victoria', 'Burnaby', 'Richmond', 'Abbotsford']
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
list_shortterm(size: int, lat: float, locale: str, long: float, unit: str) -> list[ListShorttermRow]
```
List shortterm from GET /api/v1/shortterm?count={count}&lat={lat}&locale={locale}&long={long}&unit={unit}.
size: size (query count); example '6'
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-CA'
long: query (query long); example '-114.05'
unit: query (query unit); example 'metric'
Returns ListShorttermRow rows:
  period (int | None; raw period): 4
  date (str | None; raw time.local): '2026-11-03T14:00'
  date_2 (str | None; raw time.utc): '2026-11-03T20:00'
  weatherCode_value (str | None; raw weatherCode.value): 'S+'
  weatherCode_icon (int | None; raw weatherCode.icon): 2
  description (str | None; raw weatherCode.text): 'Mainly sunny'
  weatherCode_bgImage (str | None; raw weatherCode.bgImage): 'clearday'
  cloudCover (int | None; raw cloudCover): 50
  potentialForThunder (None; raw potentialForThunder): None
  temperature_value (int | None; raw temperature.value): 12
  temperature_reliability (None; raw temperature.reliability): None
  dewPoint (int | None; raw dewPoint): -1
  feelsLike (int | None; raw feelsLike): 11
  wind_direction (str | None; raw wind.direction): 'NW'
  wind_speed (int | None; raw wind.speed): 9
  wind_gust (int | None; raw wind.gust): 18
  wind_reliability (None; raw wind.reliability): None
  wind_degree (int | None; raw wind.degree): 315
  count (int | None; raw pop): 20
  pressure (float | None; raw pressure): 101.7
  relativeHumidity (int | None; raw relativeHumidity): 56
  rain_value (int | None; raw rain.value): 0
  rain_range (str | None; raw rain.range): '0'
  snow_value (int | None; raw snow.value): 0
  snow_range (str | None; raw snow.range): '0'
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
detail_temperature(lat: float, locale: str, long: float, unit: str) -> list[DetailTemperatureRow]
```
Detail temperature from GET /api/v1/historical/temperature?lat={lat}&locale={locale}&long={long}&unit={unit}.
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-CA'
long: query (query long); example '-114.05'
unit: query (query unit); example 'metric'
Returns DetailTemperatureRow rows:
  date (str | None; raw timestamp): '2026-11-02T00:00:00-06:00'
  date_2 (int | None; raw temperature.maximum): 11
  temperature_minimum (int | None; raw temperature.minimum): -4
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
list_playlists() -> list[ListPlaylistsRow]
```
List playlists from GET /v2/playlists/HtPmBhvM.
Returns ListPlaylistsRow rows:
  title (str | None; raw title): 'This beloved 104-year-old tortoise is recovering after surgery in Halifax'
  id (str | None; raw mediaid): 'CF6rfBzC'
  url (str | None; raw link): 'https://cdn.jwplayer.com/previews/CF6rfBzC'
  url_2 (str | None; raw image): 'https://cdn.jwplayer.com/v2/media/CF6rfBzC/poster.jpg?width=720'
  url_3 (list | None; raw images): [{'src': 'https://cdn.jwplayer.com/v2/media/CF6rfBzC/poster.jpg?width=320', 'width': 320, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/CF6rfBzC/poster.jpg?width=480', 'width': 480, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/CF6rfBzC/poster.jpg?width=640', 
  id_2 (str | None; raw feedid): 'HtPmBhvM'
  id_3 (str | None; raw siteid): 'LaXZSrkm'
  duration (int | None; raw duration): 75
  content_source_type (str | None; raw content_source_type): 'file'
  date (int | None; raw pubdate): 1793368593
  date_2 (int | None; raw updated): 1793632633
  description (str | None; raw description): '104-year-old Gus, the oldest living gopher tortoise in the world, is now recovering from bladder stone surgery at Nova Scotia’s Museum of Natural History in Halifax. '
  tags (str | None; raw tags): 'Canada,halifax,nova scotia,twnfeed,animals,nathan Coleman,inactive,TWN,ncoleman,en-CA,museum of natural history,atlbureau,AD_SUPPORTED,twnreport,HB2081,Gus the tortoise,Nova Scotia Museum of Natural History,animal surgery,reptile care,tortoise recovery'
  url_4 (list | None; raw sources): [{'file': 'https://cdn.jwplayer.com/manifests/CF6rfBzC.m3u8', 'type': 'application/vnd.apple.mpegurl'}, {'file': 'https://cdn.jwplayer.com/videos/CF6rfBzC-wGE1hsGw.mp4', 'type': 'video/mp4', 'height': 180, 'width': 320, 'label': '180p', 'bitrate': 368387, 'filesize': 3453632, 'framerate': 30.0}, {'f
  tracks (list | None; raw tracks): [{'file': 'https://cdn.jwplayer.com/tracks/u3a8rYSL.vtt', 'kind': 'captions', 'label': 'HB2081'}, {'file': 'https://cdn.jwplayer.com/strips/CF6rfBzC-120.vtt', 'kind': 'thumbnails'}]
  id_4 (list | None; raw jwpseg): ['2003O3EQZQ', '20035S2VRK', '20031028', '20031022', '20031014', '20031010', '20010465', '20010464', '20010429', '20010422', '20010232', '20010223', '18050001', '18040008', '18040002', '18030094', '18030060', '18010465', '18010464', '18010429', '18010422', '18010232', '18010223', '17add97bb3d275e3fa
  id_5 (str | None; raw c2): '6035832'
  captions_service_level (str | None; raw captions_service_level): 'Machine captions'
  date_3 (str | None; raw captions_turnaround): ''
  category (str | None; raw category): 'Animals'
  city (str | None; raw city): 'HALIFAX'
  country (str | None; raw country): 'Canada'
  date_4 (str | None; raw dateshot): ''
  economics (str | None; raw economics): 'AD_SUPPORTED'
  episodeNumber (str | None; raw episodeNumber): ''
  isPartOfSeries (str | None; raw isPartOfSeries): ''
  language (str | None; raw language): 'en-CA'
  media_language (str | None; raw media_language): 'en-US'
  id_6 (str | None; raw ns_st_cl): '75175'
  id_7 (str | None; raw ns_st_ct): 'vc00'
  id_8 (str | None; raw ns_st_pr): 'HB2081'
  ns_st_sn (str | None; raw ns_st_sn): ''
  id_9 (str | None; raw ns_st_stc): '5027'
  ns_st_tep (str | None; raw ns_st_tep): ''
  owner (str | None; raw owner): ''
  province (str | None; raw province): 'Nova Scotia'
  seasonNumber (str | None; raw seasonNumber): ''
  seriesName (str | None; raw seriesName): ''
  status (str | None; raw status): 'active'
  v_e_team (str | None; raw v_e_team): 'nathan Coleman'
  weather_info (str | None; raw weather_info): ''
  weather_phenomenon (str | None; raw weather_phenomenon): ''
  weather_terms (str | None; raw weather_terms): ''
  captions_status (str | None; raw captions_status): 'Completed'
  id_10 (str | None; raw brightcove_id): None
  originalName (str | None; raw originalName): None
  ns_st_tpr (str | None; raw ns_st_tpr): None
  ns_st_ci (str | None; raw ns_st_ci): None
  date_5 (str | None; raw updated_at): None
  delivery_type (str | None; raw delivery_type): None
  updated_by_type (str | None; raw updated_by_type): None
  id_11 (str | None; raw updated_by_id): None
  updated_by_email (str | None; raw updated_by_email): None
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
list_daily(lat: float, locale: str, long: float, month: int, unit: str, year: int) -> list[ListDailyRow]
```
List daily from GET /api/v1/historical/averages/daily?lat={lat}&locale={locale}&long={long}&month={month}&unit={unit}&year={year}.
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-CA'
long: query (query long); example '-114.05'
month: query (query month); example '11'
unit: query (query unit); example 'metric'
year: query (query year); example '2026'
Returns ListDailyRow rows:
  date (str | None; raw timestamp): '2026-11-01T00:00:00-06:00'
  temperatureMax (int | None; raw temperatureMax): 7
  temperatureMin (int | None; raw temperatureMin): -3
  feelsLikeMax (int | None; raw feelsLikeMax): 5
  feelsLikeMin (int | None; raw feelsLikeMin): -7
  relativeHumidity (int | None; raw relativeHumidity): 65
  cloudCover (int | None; raw cloudCover): 55
  wind_speed (int | None; raw wind.speed): 11
  snow_value (float | None; raw snow.value): 3.5
  rain_value (float | None; raw rain.value): 0.8
  count (int | None; raw precipitationFrequency): 22
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
detail_rating(rating_id: str) -> list[DetailRatingRow]
```
Detail rating from GET /rating/{path_2}.
rating_id: id (path path_2); example '6f22b6f9-9643-47d7-94a7-853ecff8bb11'
Returns DetailRatingRow rows:
  value (str; raw $): '<style data-styled="true" data-styled-version="5.3.7">.dZLUUc.dZLUUc *{box-sizing:border-box;font-family:\'Inter\',sans-serif;color:#0F161C;}/*!sc*/\ndata-styled.g1[id="sc-bcPLoT"]{content:"dZLUUc,"}/*!sc*/\n.dFbmRl.dFbmRl{-webkit-align-items:center;-webkit-box-align:center;-ms-flex-align:center;al
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
detail_observation(lat: float, locale: str, long: float) -> list[DetailObservationRow]
```
Detail observation from GET /api/v3/allergen/pollen/observation?lat={lat}&locale={locale}&long={long}.
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-ca'
long: query (query long); example '-114.05'
Returns DetailObservationRow rows:
  value (object; raw $): []
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
list_national() -> list[ListNationalRow]
```
List national from GET /v1/en-CA/lineups/trendingNow/national.
Returns ListNationalRow rows:
  id (str | None; raw sys.id): '18QjmtxUwnlOH1KAdsXrcH'
  sys___typename (str | None; raw sys.__typename): 'Sys'
  field__typename (str | None; raw __typename): 'LineupArticleRegion'
  count (list | None; raw regionCollection.items): []
  regionCollection___typename (str | None; raw regionCollection.__typename): 'LineupArticleRegionRegionCollection'
  title (None | str; raw alternateHeadline): None
  articleOrVideo___typename (str | None; raw articleOrVideo.__typename): 'NewsArticle'
  id_2 (str | None; raw articleOrVideo.sys.id): '2tL7YUb27IJ1O3lVXwYAxz'
  date (str | None; raw articleOrVideo.sys.publishedAt): '2026-11-01T11:01:11.032Z'
  date_2 (str | None; raw articleOrVideo.sys.firstPublishedAt): '2026-11-01T11:01:11.032Z'
  articleOrVideo_sys___typename (str | None; raw articleOrVideo.sys.__typename): 'Sys'
  articleOrVideo_contentSource (object | None; raw articleOrVideo.contentSource): None
  articleOrVideo_sponsor (object | None; raw articleOrVideo.sponsor): None
  date_3 (str | None; raw articleOrVideo.effectiveDate): '2026-11-01T06:00:00.000-04:00'
  articleOrVideo_headline (str | None; raw articleOrVideo.headline): 'Two historic events paint a question mark over Canada’s November'
  url (str | None; raw articleOrVideo.slug): 'november-2026-weather-outlook-canada-two-historic-events-paint-a-question-mark'
  articleOrVideo_visualFlag (None; raw articleOrVideo.visualFlag): None
  articleOrVideo_brandLocale (str | None; raw articleOrVideo.brandLocale): 'en-CA'
  articleOrVideo_keywordKeys (object | None; raw articleOrVideo.keywordKeys): ['temperatures', 'polar-vortex', 'el-nino']
  articleOrVideo_thumbnail___typename (str | None; raw articleOrVideo.thumbnail.__typename): 'Asset'
  url_2 (str | None; raw articleOrVideo.thumbnail.url): 'https://images.twnmm.com/c55i45ef3o2a/5g1KxYEPq3adoVf1ln9THJ/796bf1926c9973780f53b6171b796de0/November_2026_Outlook_Thumbnail.png'
  articleOrVideo_thumbnail_height (int | None; raw articleOrVideo.thumbnail.height): 1080
  articleOrVideo_thumbnail_width (int | None; raw articleOrVideo.thumbnail.width): 1920
  id_3 (str | None; raw articleOrVideo.category.sys.id): '3v5reUeSmDIIspBVz81l47'
  articleOrVideo_category_sys___typename (str | None; raw articleOrVideo.category.sys.__typename): 'Sys'
  articleOrVideo_category___typename (str | None; raw articleOrVideo.category.__typename): 'ContentCategory'
  articleOrVideo_category_name (str | None; raw articleOrVideo.category.name): 'Forecasts'
  url_3 (str | None; raw articleOrVideo.category.url): 'weather/forecasts'
  articleOrVideo_category_key (str | None; raw articleOrVideo.category.key): 'forecasts'
  articleOrVideo_category_colour (str | None; raw articleOrVideo.category.colour): '#BE9207'
  url_4 (str | None; raw articleOrVideo.category.categoryUrl): 'weather'
  url_5 (str | None; raw articleOrVideo.category.subcategoryUrl): 'forecasts'
  articleOrVideo_category_order (int | None; raw articleOrVideo.category.order): 1
  title_2 (str | None; raw articleOrVideo.category.pageMetadata.title): 'Weather Forecasts'
  description (str | None; raw articleOrVideo.category.pageMetadata.description): 'The latest Weather Forecast news stories from The Weather Network'
  articleOrVideo_category_backgroundImage___typename (str | None; raw articleOrVideo.category.backgroundImage.__typename): 'Asset'
  url_6 (str | None; raw articleOrVideo.category.backgroundImage.url): 'https://images.twnmm.com/c55i45ef3o2a/mbmRuPE9TaxoMbxuCbK5M/8212d79e8a1d1cc5d2391e491ee61e41/example.jpeg'
  count_2 (int | None; raw articleOrVideo.category.backgroundImage.height): 1174
  articleOrVideo_category_backgroundImage_width (int | None; raw articleOrVideo.category.backgroundImage.width): 2400
  id_4 (str | None; raw articleOrVideo.author.sys.id): '23Gi46cy99JJZHd9xtEbyi'
  articleOrVideo_author_sys___typename (str | None; raw articleOrVideo.author.sys.__typename): 'Sys'
  articleOrVideo_author___typename (str | None; raw articleOrVideo.author.__typename): 'Author'
  articleOrVideo_author_name (str | None; raw articleOrVideo.author.name): 'Forecast Centre'
  articleOrVideo_author_jobTitle (None | str; raw articleOrVideo.author.jobTitle): 'The Weather Network'
  url_7 (str | None; raw articleOrVideo.author.url): 'forecast-centre'
  url_8 (object | None; raw articleOrVideo.author.image): {'__typename': 'Asset', 'url': 'https://images.twnmm.com/c55i45ef3o2a/6e42N68JQPLj12eaLtgpuU/59bfad5ae9757e28587578d0db788ab7/MM_Logo.png', 'height': 1038, 'width': 1212}
  url_9 (str | None; raw articleOrVideo.path): '/en/news/weather/forecasts/november-2026-weather-outlook-canada-two-historic-events-paint-a-question-mark'
  id_5 (str | None; raw newsArticleID): '2tL7YUb27IJ1O3lVXwYAxz'
  newsAuthor (str | None; raw newsAuthor): 'Forecast Centre'
  newsCategory (str | None; raw newsCategory): 'forecasts'
  newsKeyword (str | None; raw newsKeyword): 'temperatures|polar-vortex|el-nino'
  newsSource (str | None; raw newsSource): ''
  newsSponsor (str | None; raw newsSponsor): ''
  title_3 (str | None; raw newsTitle): 'Two historic events paint a question mark over Canada’s November'
  date_4 (str | None; raw newsUpdateDate): '2026-11-01'
  date_5 (str | None; raw newsPublicationDate): '2026-11-01'
  title_4 (str | None; raw pageName): 'news: weather: forecasts: Two historic events paint a question mark over Canada’s November'
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
list_longterm(size: int, lat: float, locale: str, long: float, page: int, unit: str) -> list[ListLongtermRow]
```
List longterm from GET /api/v1/longterm?count={count}&lat={lat}&locale={locale}&long={long}&offset={offset}&unit={unit}.
size: size (query count); example '15'
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-CA'
long: query (query long); example '-114.05'
page: page (query offset); example '0'
unit: query (query unit); example 'metric'
Returns ListLongtermRow rows:
  date (str | None; raw time.local): '2026-11-03T06:00'
  date_2 (str | None; raw time.utc): '2026-11-03T12:00'
  maxTemperature (None; raw maxTemperature): None
  minTemperature (None; raw minTemperature): None
  rain_value (float | None; raw rain.value): 0
  rain_range (str | None; raw rain.range): '0'
  snow_value (int | None; raw snow.value): 0
  snow_range (str | None; raw snow.range): '0'
  hoursOfSun (int | None; raw hoursOfSun): 6
  day_weatherCode_value (str | None; raw day.weatherCode.value): 'S+'
  day_weatherCode_icon (int | None; raw day.weatherCode.icon): 2
  description (str | None; raw day.weatherCode.text): 'Mainly sunny'
  day_weatherCode_bgImage (str | None; raw day.weatherCode.bgImage): 'clearday'
  day_cloudCover (int | None; raw day.cloudCover): 40
  day_potentialForThunder (None; raw day.potentialForThunder): None
  day_temperature_value (int | None; raw day.temperature.value): 12
  day_temperature_reliability (None; raw day.temperature.reliability): None
  day_feelsLike (int | None; raw day.feelsLike): 11
  day_wind_direction (str | None; raw day.wind.direction): 'NW'
  day_wind_speed (int | None; raw day.wind.speed): 13
  day_wind_gust (int | None; raw day.wind.gust): 20
  day_wind_reliability (None; raw day.wind.reliability): None
  day_wind_degree (int | None; raw day.wind.degree): 315
  count (int | None; raw day.pop): 20
  day_pressure (None; raw day.pressure): None
  day_relativeHumidity (int | None; raw day.relativeHumidity): 40
  day_rain_value (int | None; raw day.rain.value): 0
  day_rain_range (str | None; raw day.rain.range): '0'
  day_snow_value (int | None; raw day.snow.value): 0
  day_snow_range (str | None; raw day.snow.range): '0'
  night_weatherCode_value (str | None; raw night.weatherCode.value): 'BN'
  night_weatherCode_icon (int | None; raw night.weatherCode.icon): 20
  title (str | None; raw night.weatherCode.text): 'Partly cloudy'
  night_weatherCode_bgImage (str | None; raw night.weatherCode.bgImage): 'clearnight'
  night_cloudCover (None; raw night.cloudCover): None
  night_potentialForThunder (None; raw night.potentialForThunder): None
  night_temperature_value (int | None; raw night.temperature.value): -1
  night_temperature_reliability (None; raw night.temperature.reliability): None
  night_feelsLike (int | None; raw night.feelsLike): -5
  night_wind_direction (str | None; raw night.wind.direction): 'NW'
  night_wind_speed (int | None; raw night.wind.speed): 10
  night_wind_gust (int | None; raw night.wind.gust): 15
  night_wind_reliability (None; raw night.wind.reliability): None
  night_wind_degree (int | None; raw night.wind.degree): 315
  night_pop (int | None; raw night.pop): 20
  night_pressure (None; raw night.pressure): None
  night_relativeHumidity (int | None; raw night.relativeHumidity): 86
  night_rain_value (float | None; raw night.rain.value): 0
  night_rain_range (str | None; raw night.rain.range): '0'
  night_snow_value (int | None; raw night.snow.value): 0
  night_snow_range (str | None; raw night.snow.range): '0'
  dayType (str | None; raw dayType): 'weekday'
  count_2 (int | None; raw pop): 20
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
detail_current() -> list[DetailCurrentRow]
```
Detail current from GET /en/city/ca/alberta/calgary/current.
Returns DetailCurrentRow rows:
  title (str | None; raw title): 'Calgary, AB Current Weather - The Weather Network'
  headings (list | None; raw headings): ['Hourly', 'Today’s Conditions', '7 Days', '14 Days', 'Radar Map', 'Weather for more locations']
  links (list | None; raw links): [{'text': 'Full 72 hours', 'href': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/hourly'}, {'text': '12pm 7 ° Feels 5 20% 1pm 9 ° Feels 7 20% 2pm 11 ° Feels 10 20% 3pm 12 ° Feels 11 20% 4pm 11 ° Feels 10 20%', 'href': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/hour
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['-- Sunrise -- Sunset -- No Data Available', 'Wind -- Gust: -- No Data Available', 'Pressure -- No Data Available', 'Humidity -- No Data Available', 'Visibility -- No Data Available', 'Ceiling -- No Data Available', 'Yesterday -- No Data Available']
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current', 'mark_ms': 7900.74, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]

```python
detail_observation_2(lat: float, locale: str, long: float, unit: str) -> list[DetailObservation2Row]
```
Detail observation from GET /api/v1/observation?lat={lat}&locale={locale}&long={long}&unit={unit}.
lat: query (query lat); example '51.028'
locale: query (query locale); example 'en-CA'
long: query (query long); example '-114.05'
unit: query (query unit); example 'metric'
Returns DetailObservation2Row rows:
  date (str | None; raw observation.time.local): '2026-11-03T11:55'
  date_2 (str | None; raw observation.time.utc): '2026-11-03T17:55'
  observation_weatherCode_value (str | None; raw observation.weatherCode.value): '-SCT'
  observation_weatherCode_icon (int | None; raw observation.weatherCode.icon): 1
  description (str | None; raw observation.weatherCode.text): 'Clear'
  observation_weatherCode_bgimage (str | None; raw observation.weatherCode.bgimage): 'clearday'
  observation_weatherCode_overlay (str | None; raw observation.weatherCode.overlay): 'sunny'
  observation_temperature (int | None; raw observation.temperature): 9
  observation_dewPoint (int | None; raw observation.dewPoint): -7
  observation_feelsLike (int | None; raw observation.feelsLike): 7
  observation_wind_direction (str | None; raw observation.wind.direction): 'E'
  observation_wind_speed (int | None; raw observation.wind.speed): 11
  observation_wind_gust (int | None; raw observation.wind.gust): 17
  observation_wind_degree (int | None; raw observation.wind.degree): 90
  observation_relativeHumidity (int | None; raw observation.relativeHumidity): 32
  observation_pressure_value (float | None; raw observation.pressure.value): 101.9
  observation_pressure_trendKey (int | None; raw observation.pressure.trendKey): 2
  observation_visibility (int | None; raw observation.visibility): 48
  observation_ceiling (int | None; raw observation.ceiling): 9100
  url (str | None; raw display.imageUrl): 'https://icons.twnmm.com/wx_icons/v2/'
  display_unit_temperature (str | None; raw display.unit.temperature): 'C'
  display_unit_dewPoint (str | None; raw display.unit.dewPoint): 'C'
  display_unit_wind (str | None; raw display.unit.wind): 'km/h'
  display_unit_relativeHumidity (str | None; raw display.unit.relativeHumidity): '%'
  display_unit_pressure (str | None; raw display.unit.pressure): 'kPa'
  display_unit_visibility (str | None; raw display.unit.visibility): 'km'
  display_unit_ceiling (str | None; raw display.unit.ceiling): 'm'
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}, {'index': 2, 'kind': 'navigate', 'target': 'https://www.theweathernetwork.com/en', 'mark_ms': 143.67, 'target_id': '5DE647B3798CB2EC39075AE8C541298B'}]
