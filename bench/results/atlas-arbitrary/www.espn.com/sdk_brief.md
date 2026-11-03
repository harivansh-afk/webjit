```python
list_content() -> list[ListContentRow]
```
List content from GET /.
Returns ListContentRow rows:
  title (str | None; raw title): 'ESPN - Serving Sports Fans. Anytime. Anywhere.'
  headings (list | None; raw headings): ['Customize ESPN', "Off-court turmoil and on-court woes: How the Knicks' title defense got chaotic -- fast", "CFP Bubble Watch: Three things to watch during tonight's first ranking", 'Playoff tiers: How 29 contenders to make the field of 12 stack up', "Why there's so much on the line for Notre Dame 
  links (list | None; raw links): [{'text': 'Sign Up Now', 'href': 'https://plus.espn.com/?ex_cid=ESPN-ESPN-Web-Left_Rail-Evergreen-Brand-espncom-desktop-leftrail-dtc-promo-US-EN'}, {'text': 'Watch Now', 'href': 'https://www.espn.com/watch/?om-navmethod=dtc-promo-left-rail&addata=dtc-promo-left-rail'}, {'text': 'Subscribe Now', 'hre
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Subscribe Now', 'Oilers vs. Devils', 'College Football Playoff Top 25', 'NCAA Football (Week 10)', 'NHL Power Play', "NCAA Men's Basketball", "Live: NCAA Women's Basketball", 'NFL Primetime', 'SportsCenter For You', "Men's Hoops Schedule", "Women's Hoops Schedule", 'MLB Free Agency', 'Fantasy Foot
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.espn.com/', 'mark_ms': 27.75, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]

```python
search_result_types(filter: bool, filter_: str, size: int, page: int, filter__: str, playabilitySource: str, q: str, filter___: str) -> list[SearchResultTypesRow]
```
Search result types from GET /apis/search/v2?dtciVideoSearch={dtciVideoSearch}&lang={lang}&limit={limit}&page={page}&platform={platform}&playabilitySource={playabilitySource}&query={query}&region={region}.
filter: filter (query dtciVideoSearch); example 'true'
filter_: filter (query lang); example 'en'
size: size (query limit); example '10'
page: page (query page); example '1'
filter__: filter (query platform); example 'web'
playabilitySource: query (query playabilitySource); example 'playbackId'
q: query (query query); example 'NBA standings'
filter___: filter (query region); example 'us'
Returns SearchResultTypesRow rows:
  type (str | None; raw type): 'promoted'
  count (int | None; raw totalFound): 1
  page (int | None; raw page): 1
  count_2 (int | None; raw limit): 1
  title (str | None; raw displayName): 'Featured'
  contents (list | None; raw contents): [{'displayName': 'NBA Standings', 'description': 'NBA standings including playoff seeds and Vs. Division records', 'subtitle': 'NBA standings including playoff seeds and Vs. Division records', 'link': {'app': 'sportscenter://x-callback-url/showClubhouse?uid=s:40~l:46&section=standings', 'web': 'http
Observed UI action: [{'index': 37, 'kind': 'navigate', 'target': 'https://www.espn.com/search/_/q/NBA%20standings', 'mark_ms': 25067.27, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]

```python
list_content_2(content_id: int, lang: str, size: int) -> list[ListContent2Row]
```
List content from GET /apis/site/v2/content/{path_5}/categories?lang={lang}&limit={limit}.
content_id: id (path path_5); example '14274856'
lang: query (query lang); example 'en'
size: size (query limit); example '50'
Returns ListContent2Row rows:
  id (str | None; raw id): '9572'
  name (str | None; raw name): 'NFL'
  description (str | None; raw description): 'NFL'
  categoryKey (str | None; raw categoryKey): 'Sport~28~28'
  url (str | None; raw recreation.$ref): 'http://sports.core.api.espn.pvt/v2/content/recreation/28?lang=en&region=us'
  logos (list | None; raw logos): [{'href': 'https://a.espncdn.com/i/teamlogos/leagues/500/nfl.png', 'width': 500, 'height': 500, 'alt': '', 'rel': ['full', 'default'], 'lastUpdated': '2018-06-05T12:07Z'}, {'href': 'https://a.espncdn.com/i/teamlogos/leagues/500-dark/nfl.png', 'width': 500, 'height': 500, 'alt': '', 'rel': ['full', '
  type (str | None; raw type): 'league'
Observed UI action: [{'index': 37, 'kind': 'navigate', 'target': 'https://www.espn.com/search/_/q/NBA%20standings', 'mark_ms': 25067.27, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]

```python
list_standings() -> list[ListStandingsRow]
```
List standings from GET /nba/standings.
Returns ListStandingsRow rows:
  title (str | None; raw title): 'NBA Standings - 2026-27 season - ESPN'
  headings (list | None; raw headings): ['NBA Standings 2026-27', 'Glossary', "Karabell's notebook: Gobert's slow start, Zion's steals, and five other nuggets", 'Shams to McAfee: Luka Doncic has been a treat to watch', 'NBA defends Rwanda partnership in letter to concerned senators']
  links (list | None; raw links): [{'text': 'League', 'href': 'https://www.espn.com/nba/standings/_/group/league'}, {'text': 'Conference', 'href': 'https://www.espn.com/nba/standings'}, {'text': 'Division', 'href': 'https://www.espn.com/nba/standings/_/group/division'}, {'text': 'PHI', 'href': 'https://www.espn.com/nba/team/_/name/p
  tables (list | None; raw tables): [[[''], ['1 PHI Philadelphia 76ers'], ['2 DET Detroit Pistons'], ['3 BOS Boston Celtics'], ['4 WSH Washington Wizards'], ['5 TOR Toronto Raptors'], ['6 CLE Cleveland Cavaliers'], ['7 ATL Atlanta Hawks'], ['8 NY New York Knicks'], ['9 CHA Charlotte Hornets'], ['10 MIA Miami Heat'], ['ORL Orlando Magi
  text_blocks (list | None; raw text_blocks): ['Teams seeded 7-10 in each conference will compete in a play-in tournament at the end of the regular season.', 'W : Wins', 'L : Losses', 'PCT : Winning Percentage', 'GB : Games Back', 'HOME : Home Record', 'AWAY : Away Record', 'DIV : Division Record', 'CONF : Conference Record', 'PPG : Points Per 
Observed UI action: [{'index': 46, 'kind': 'navigate', 'target': 'https://www.espn.com/nba/standings', 'mark_ms': 29501.18, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]

```python
list_message(message_id: int, message_id_: int) -> list[ListMessageRow]
```
List message from GET /FastcastService/pubsub/profiles/{path_4}/topic/event-topevents/message/{path_8}/checkpoint.
message_id: other (path path_4); example '12000'
message_id_: id (path path_8); example '31077341'
Returns ListMessageRow rows:
  id (str | None; raw id): '20'
  id_2 (str | None; raw uid): 's:20'
  id_3 (str | None; raw guid): '60459870-f8fc-3b3a-a6b9-d8af4bf19223'
  name (str | None; raw name): 'Football'
  slug (str | None; raw slug): 'football'
  url (list | None; raw logos): [{'href': 'https://a.espncdn.com/combiner/i?img=/redesign/assets/img/icons/ESPN-icon-football-college.png', 'alt': '', 'rel': ['full', 'default'], 'width': 500, 'height': 500}, {'href': 'https://a.espncdn.com/guid/60459870-f8fc-3b3a-a6b9-d8af4bf19223/logos/default-dark.png', 'alt': '', 'rel': ['full
  leagues (list | None; raw leagues): [{'id': '23', 'uid': 's:20~l:23', 'name': 'NCAA - Football', 'abbreviation': 'NCAAF', 'shortName': 'NCAA Football', 'slug': 'college-football', 'tag': 'college-football', 'isTournament': False, 'smartdates': [{'label': 'Week 9', 'season': 2026, 'seasontype': 2, 'week': 9}, {'label': 'Week 10', 'seas
Observed UI action: [{'kind': 'click', 'target': 'SPAN Menu', 'page_url': 'https://www.espn.com/', 'index': 19, 'mark_ms': 9992.44, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}, {'index': 44, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/api2/aframe', 'mark_ms': 28297.85, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]

```python
search_postal_code(postal_code_id: int, displayEvents: bool, displayNow: bool, size: int, source: str) -> list[SearchPostalCodeRow]
```
Suggest postal code from GET /apis/v2/recommendations/postalCode/{path_5}?displayEvents={displayEvents}&displayNow={displayNow}&limit={limit}&source={source}.
postal_code_id: id (path path_5); example '22903'
displayEvents: query (query displayEvents); example 'true'
displayNow: query (query displayNow); example 'true'
size: size (query limit); example '15'
source: query (query source); example 'ESPN.com - FAM'
Returns SearchPostalCodeRow rows:
  id (int | None; raw type.id): 2
  type_name (str | None; raw type.name): 'Favorite Teams'
  type_code (str | None; raw type.code): 'teams'
  type_isDeletable (bool | None; raw type.isDeletable): True
  count (int | None; raw type.maxAllowed): 25
  id_2 (str | None; raw metaData.sportId): '23'
  id_3 (str | None; raw metaData.teamId): '2390'
  id_4 (str | None; raw metaData.team.id): '23:2390'
  metaData_team_slug (str | None; raw metaData.team.slug): 'miami-hurricanes'
  metaData_team_location (str | None; raw metaData.team.location): 'Miami'
  metaData_team_abbreviation (str | None; raw metaData.team.abbreviation): 'MIA'
  metaData_team_color (str | None; raw metaData.team.color): 'f47423'
  metaData_team_alternateColor (str | None; raw metaData.team.alternateColor): '035131'
  metaData_team_links (list | None; raw metaData.team.links): [{'language': 'en-US', 'rel': ['clubhouse', 'desktop', 'team'], 'href': 'https://www.espn.com/college-football/team/_/id/2390/miami-hurricanes', 'text': 'Clubhouse', 'shortText': 'Clubhouse', 'isExternal': False, 'isPremium': False}, {'language': 'en-US', 'rel': ['clubhouse', 'mobile', 'team'], 'hre
  id_5 (str | None; raw metaData.team.guid): '2b3657a5-caae-31a2-899a-0d09df0f7bed'
  id_6 (str | None; raw metaData.team.uid): 's:20~l:23~t:2390'
  metaData_team_text (str | None; raw metaData.team.text): 'Miami Hurricanes'
  metaData_team_name (str | None; raw metaData.team.name): 'Hurricanes'
  metaData_team_sportAbbreviation (str | None; raw metaData.team.sportAbbreviation): 'COLLEGE-FOOTBALL'
  metaData_team_sportSlug (str | None; raw metaData.team.sportSlug): 'COLLEGE-FOOTBALL'
  metaData_team_sportName (str | None; raw metaData.team.sportName): 'COLLEGE-FOOTBALL'
  metaData_team_weight (int | None; raw metaData.team.weight): 15
  url (str | None; raw metaData.team.coreRef.$ref): 'http://sports.core.api.espn.com/v2/sports/football/leagues/college-football/seasons/2026/teams/2390?lang=en&region=us'
  metaData_team_coreData_logos (list | None; raw metaData.team.coreData.logos): [{'href': 'https://a.espncdn.com/i/teamlogos/ncaa/500/2390.png', 'width': 500, 'height': 500, 'alt': '', 'rel': ['full', 'default'], 'lastUpdated': '2025-12-19T22:33Z'}, {'href': 'https://a.espncdn.com/i/teamlogos/ncaa/500-dark/2390.png', 'width': 500, 'height': 500, 'alt': '', 'rel': ['full', 'dark
  url_2 (str | None; raw metaData.team.coreData.college.$ref): 'http://sports.core.api.espn.com/v2/colleges/2390?lang=en&region=us'
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.espn.com/', 'mark_ms': 27.75, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}, {'index': 1, 'kind': 'navigate', 'target': 'https://www.espn.com/', 'mark_ms': 27.75, 'target_id': '5F6728C7FFF9399BE4A26BC4FFD39753'}]
