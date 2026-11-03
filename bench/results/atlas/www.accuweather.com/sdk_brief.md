```python
list_content() -> list[ListContentRow]
```
List content from GET /.
Returns ListContentRow rows:
  title (str | None; raw title): 'Local, National, & Global Daily Weather Forecast | AccuWeather'
  headings (list | None; raw headings): ['Around the Globe', 'Hurricane Tracker', 'Severe Weather', 'Radar & Maps', 'News & Features', 'Astronomy', 'Business', 'Climate', 'Health', 'Recreation', 'Sports', 'Travel', 'Warnings', 'Data Suite', 'Forensics', 'Advertising', 'Superior Accuracy™', 'Video', 'Winter Center', 'Around the Globe', 'Hu
  links (list | None; raw links): [{'text': 'Go Back', 'href': 'https://www.accuweather.com/pwa'}, {'text': 'For Business', 'href': 'https://afb.accuweather.com'}, {'text': 'Warnings', 'href': 'https://afb.accuweather.com/accuweather-skyguard'}, {'text': 'Data Suite', 'href': 'https://afb.accuweather.com/accuweather-data-suite'}, {'
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['For Business', '|', 'Warnings', 'Data Suite', 'Forensics', 'Advertising', 'Superior Accuracy™', 'Around the Globe', 'United States Weather Conditions See more', 'Top Stories', 'Severe Weather', 'Severe storms threaten Plains, Election Day plans', '4 hours ago', 'Weather News', 'Flooding forces Ele
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.accuweather.com/', 'mark_ms': 39.26, 'target_id': 'C58EFAB7EE854D45A2F7A0A628D7E904'}]

```python
detail_weather_forecast(weather_forecast_id: int, weather_forecast_id_: int, filter: str) -> list[DetailWeatherForecastRow]
```
Detail weather forecast from GET /en/us/new-york/{path_4}/weather-forecast/{path_6}?type={type}.
weather_forecast_id: id (path path_4); example '10021'
weather_forecast_id_: id (path path_6); example '349727'
filter: filter (query type); example 'locality'
Returns DetailWeatherForecastRow rows:
  title (str | None; raw title): 'New York, NY Weather Forecast | AccuWeather'
  headings (list | None; raw headings): ['New York, NY', 'Around the Globe', 'Hurricane Tracker', 'Severe Weather', 'Radar & Maps', 'News & Features', 'Astronomy', 'Business', 'Climate', 'Health', 'Recreation', 'Sports', 'Travel', 'Warnings', 'Data Suite', 'Forensics', 'Advertising', 'Superior Accuracy™', 'Video', 'Winter Center', 'Today'
  links (list | None; raw links): [{'text': 'Go Back', 'href': 'https://www.accuweather.com/pwa'}, {'text': 'For Business', 'href': 'https://afb.accuweather.com'}, {'text': 'Warnings', 'href': 'https://afb.accuweather.com/accuweather-skyguard'}, {'text': 'Data Suite', 'href': 'https://afb.accuweather.com/accuweather-data-suite'}, {'
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['For Business', '|', 'Warnings', 'Data Suite', 'Forensics', 'Advertising', 'Superior Accuracy™', 'New York', 'Around the Globe', 'Tue, Nov 3', 'Sun and some clouds; dry for those heading to the polls Hi: 69°', 'Tonight: Mainly clear; fog late Lo: 56°', '1:06 PM', 'Rain makes a return later this wee
Observed UI action: [{'index': 10, 'kind': 'navigate', 'target': 'https://www.accuweather.com/en/us/new-york/10021/weather-forecast/349727?type=locality', 'mark_ms': 4009.01, 'target_id': 'C58EFAB7EE854D45A2F7A0A628D7E904'}]

```python
detail_current_conditions(filter: str, current_condition_id: int, filter_: bool) -> list[DetailCurrentConditionsRow]
```
Detail current conditions from GET /web-api/current-conditions?language={language}&locationKeys={locationKeys}&metric={metric}.
filter: filter (query language); example 'en-us'
current_condition_id: id (query locationKeys); example '331243'
filter_: filter (query metric); example 'false'
Returns DetailCurrentConditionsRow rows:
  p_331243_extended (None; raw 331243.extended): None
  p_331243_isDayTime (bool | None; raw 331243.isDayTime): True
  p_331243_icon (int | None; raw 331243.icon): 1
  p_331243_now (str | None; raw 331243.now): '6:06 PM'
  p_331243_phrase (str | None; raw 331243.phrase): 'Sunny'
  price (str | None; raw 331243.realFeel): '74°'
  p_331243_realFeelShade (str | None; raw 331243.realFeelShade): '70°'
  p_331243_temp (str | None; raw 331243.temp): '73°'
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.accuweather.com/', 'mark_ms': 39.26, 'target_id': 'C58EFAB7EE854D45A2F7A0A628D7E904'}]

```python
list_accuweather() -> list[ListAccuweatherRow]
```
List accuweather from GET /adops/youtube/accuweather.json.
Returns ListAccuweatherRow rows:
  kind (str | None; raw kind): 'youtube#playlistItem'
  id (str | None; raw etag): 'RALqvrkAFDI3ChK3aAruzYqo-sE'
  id_2 (str | None; raw id): 'VVV1WXFpM2hPZno2LTNIZHA2dEVKakFnLmV4OVpVWFdJc1BV'
  date (str | None; raw snippet.publishedAt): '2026-11-02T23:31:19Z'
  id_3 (str | None; raw snippet.channelId): 'UCuYqi3hOfz6-3Hdp6tEJjAg'
  title (str | None; raw snippet.title): 'Florida Plane Encounters Thunderstorm Before Terrible Crash'
  description (str | None; raw snippet.description): 'A plane crashed Sunday in Florida after flying through a quickly-growing thunderstorm. Icing may have been involved. How does a plane accumulate ice in Florida? Anna Azallion explains. #plane #crash #thunderstorm #icing \n\n» Subscribe now for more videos from AccuWeather: https://bit.ly/2TQgT0O\n\
  url (str | None; raw snippet.thumbnails.default.url): 'https://i.ytimg.com/vi/ex9ZUXWIsPU/default.jpg'
  count (int | None; raw snippet.thumbnails.default.width): 120
  count_2 (int | None; raw snippet.thumbnails.default.height): 90
  url_2 (str | None; raw snippet.thumbnails.medium.url): 'https://i.ytimg.com/vi/ex9ZUXWIsPU/mqdefault.jpg'
  count_3 (int | None; raw snippet.thumbnails.medium.width): 320
  count_4 (int | None; raw snippet.thumbnails.medium.height): 180
  url_3 (str | None; raw snippet.thumbnails.high.url): 'https://i.ytimg.com/vi/ex9ZUXWIsPU/hqdefault.jpg'
  count_5 (int | None; raw snippet.thumbnails.high.width): 480
  count_6 (int | None; raw snippet.thumbnails.high.height): 360
  url_4 (str | None; raw snippet.thumbnails.standard.url): 'https://i.ytimg.com/vi/ex9ZUXWIsPU/sddefault.jpg'
  count_7 (int | None; raw snippet.thumbnails.standard.width): 640
  count_8 (int | None; raw snippet.thumbnails.standard.height): 480
  url_5 (str | None; raw snippet.thumbnails.maxres.url): None
  count_9 (int | None; raw snippet.thumbnails.maxres.width): None
  count_10 (int | None; raw snippet.thumbnails.maxres.height): None
  title_2 (str | None; raw snippet.channelTitle): 'AccuWeather'
  id_4 (str | None; raw snippet.playlistId): 'UUuYqi3hOfz6-3Hdp6tEJjAg'
  snippet_position (int | None; raw snippet.position): 0
  snippet_resourceId_kind (str | None; raw snippet.resourceId.kind): 'youtube#video'
  id_5 (str | None; raw snippet.resourceId.videoId): 'ex9ZUXWIsPU'
  title_3 (str | None; raw snippet.videoOwnerChannelTitle): 'AccuWeather'
  id_6 (str | None; raw snippet.videoOwnerChannelId): 'UCuYqi3hOfz6-3Hdp6tEJjAg'
Observed UI action: [{'index': 14, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/api2/aframe', 'mark_ms': 5135.54, 'target_id': 'C58EFAB7EE854D45A2F7A0A628D7E904'}]
