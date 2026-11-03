```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'NPR - Breaking News, Analysis, Music, Arts & Podcasts : NPR'
  headings (list | None; raw headings): ['NPR - Breaking News, Analysis, Music, Arts & Podcasts', "It's Election Day. Control of Congress is on the line, and what else you need to know", 'Races to watch', '4 types of House races that will help explain how the midterms are unfolding', 'Here are the Senate races to watch this Election Day',
  links (list | None; raw links): [{'text': 'Elections', 'href': 'https://www.npr.org/sections/elections/'}, {'text': "It's Election Day. Control of Congress is on the line, and what else you need to know", 'href': 'https://www.npr.org/2026/11/03/nx-s1-5992757/election-day-live-updates-key-races'}, {'text': 'There are a lot of varia
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['A person walks to a polling site to vote in Alpharetta, Ga., on Tuesday. Ryan Murphy/AP hide caption', 'There are a lot of variables for how things will go today. Results will start to come in at 6 p.m. ET in Kentucky and Indiana, and then it will be off to the races.', "Here's how to watch electi
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.npr.org/', 'mark_ms': 52.67, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}, {'index': 18, 'kind': 'navigate', 'target': 'https://www.npr.org/', 'mark_ms': 3304.73, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}]

```python
detail_stations(station_id: int) -> list[DetailStationsRow]
```
Detail stations from GET /v4/stations/{path_3}.
station_id: id (path path_3); example '701'
Returns DetailStationsRow rows:
  id (str | None; raw id): 's870'
  name (str | None; raw name): 'RADIO IQ'
  status (str | None; raw status): 'Active'
  brand_displayName (str | None; raw brand.displayName): 'RADIO IQ'
Observed UI action: [{'index': 15, 'kind': 'navigate', 'target': 'https://6635101.fls.doubleclick.net/activityi;dc_pre=CIOz4I_O7JcDFdBvRwEdGdEmGg;src=6635101;type=homep0;cat=homep0;dc_lat=;dc_rdid=;tag_for_child_directed_treatment=;ord=9635298236263?', 'mark_ms': 2476.95, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}, {'index': 15, 'kind': 'navigate', 'target': 'https://6635101.fls.doubleclick.net/activityi;dc_pre=CIOz4I_O7JcDFdBvRwEdGdEmGg;src=6635101;type=homep0;cat=homep0;dc_lat=;dc_rdid=;tag_for_child_directed_treatment=;ord=9635298236263?', 'mark_ms': 2476.95, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF

```python
list_stories(size: int) -> list[ListStoriesRow]
```
List stories from GET /proxy/dynamic-content/collection/g-s1-121486?limit={limit}.
size: size (query limit); example '3'
Returns ListStoriesRow rows:
  id (str | None; raw id): 'g-s1-142886'
  url (str | None; raw url): 'https://www.npr.org/2026/09/11/g-s1-142886/trump-9-11-pentagon-iran'
  title (str | None; raw title): 'President Trump honored the families and victims of the Sept. 11 attacks'
  hasPrimaryAudio (bool | None; raw hasPrimaryAudio): False
  primaryAudioId (None; raw primaryAudioId): None
  slug (str | None; raw slug): ''
  url_2 (str | None; raw slugUrl): ''
  id_2 (str | None; raw slugId): ''
  shortTitle (str | None; raw shortTitle): "Trump's 9/11 speech"
Observed UI action: [{'index': 44, 'kind': 'navigate', 'target': 'https://cdn.permutive.app/topics.html', 'mark_ms': 6394.77, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}]

```python
list_playlists() -> list[ListPlaylistsRow]
```
List playlists from GET /v2/playlists/OYxLlhrC.
Returns ListPlaylistsRow rows:
  title (str | None; raw title): 'The voting system we use can determine the election winner'
  id (str | None; raw mediaid): 'QvDvNkVJ'
  url (str | None; raw link): 'https://cdn.jwplayer.com/previews/QvDvNkVJ'
  url_2 (str | None; raw image): 'https://cdn.jwplayer.com/v2/media/QvDvNkVJ/poster.jpg?width=720'
  url_3 (list | None; raw images): [{'src': 'https://cdn.jwplayer.com/v2/media/QvDvNkVJ/poster.jpg?width=320', 'width': 320, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/QvDvNkVJ/poster.jpg?width=480', 'width': 480, 'type': 'image/jpeg'}, {'src': 'https://cdn.jwplayer.com/v2/media/QvDvNkVJ/poster.jpg?width=640', 
  id_2 (str | None; raw feedid): 'OYxLlhrC'
  id_3 (str | None; raw siteid): 'I7gSgtcs'
  count (int | None; raw duration): 112
  content_source_type (str | None; raw content_source_type): 'file'
  date (int | None; raw pubdate): 1793654928
  date_2 (int | str | None; raw updated): 1793655008
  description (str | None; raw description): 'In elections, the math of voting systems also affects the winner.\n\nReporter: @kwongsong • Emily Kwong/NPR\nProducer: @zayrharodriguez • Zayrha Rodriguez/NPR'
  tags (str | None; raw tags): 'MSVV,2026 Midterms,NPR,Maine,Alaska,DC,Fargo,Missouri,North Dakota,Shortwave,St. Louis,approval voting,ranked choice voting'
  sources (list | None; raw sources): [{'file': 'https://cdn.jwplayer.com/manifests/QvDvNkVJ.m3u8', 'type': 'application/vnd.apple.mpegurl'}, {'file': 'https://cdn.jwplayer.com/videos/QvDvNkVJ-XB8AVjXN.m4a', 'type': 'audio/mp4', 'label': 'AAC Audio', 'bitrate': 113879, 'filesize': 1594306}, {'file': 'https://cdn.jwplayer.com/videos/QvDv
  url_4 (list | None; raw tracks): [{'file': 'https://cdn.jwplayer.com/strips/QvDvNkVJ-120.vtt', 'kind': 'thumbnails'}]
  Station (str | None; raw Station): 'NPR'
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=n-stack_n-minuteMedia_n-smaato_n-simpli.fi_r1u', 'mark_ms': 1268.21, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}, {'index': 25, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=r1u_n-stack_n-simpli.fi', 'mark_ms': 4282.52, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}]

```python
list_local_stories(local_storie_id: int, filter: str, size: int) -> list[ListLocalStoriesRow]
```
List local stories from GET /local-stories?id={id}&serviceId={serviceId}&storyCount={storyCount}.
local_storie_id: id (query id); example '319418027'
filter: filter (query serviceId); example 's870'
size: size (query storyCount); example '8'
Returns ListLocalStoriesRow rows:
  id (str | None; raw id): 'g-s870-48527'
  url (str | None; raw href): 'https://www.wvtf.org/news/2026-11-03/central-virginia-voters-sound-off-in-competitive-congressional-fight'
  title (str | None; raw title): 'Central Virginia voters sound off in competitive congressional fight'
  description (str | None; raw teaser): 'The once ruby red First Congressional District was expanded to include Richmond suburbs in 2022.'
  description_2 (str | None; raw byline): 'Brad Kutner'
  date (str | None; raw publishDate): ''
  serviceId (str | None; raw serviceId): 's870'
  hasPrimaryAudio (bool | None; raw hasPrimaryAudio): True
  id_2 (str | None; raw primaryAudioId): 'g-s870-48546'
  url_2 (str | None; raw imageUrl): 'https://npr.brightspotcdn.com/dims3/default/strip/false/crop/648x365+0+26/resize/648x365!/?url=http%3A%2F%2Fnpr-brightspot.s3.amazonaws.com%2F58%2Ff9%2Ff1b0a9f044a595e61cacdaf560fb%2Fva01-voters.png'
  imageTitle (str | None; raw imageTitle): 'VA01 voters.png'
  imageRights (str | None; raw imageRights): 'Brad Kutner/Radio IQ'
  url_3 (str | None; raw imageRightsUrl): ''
  description_3 (str | None; raw imageCaption): "Residents of Virginia's First Congressional district vote on election day 2026."
Observed UI action: [{'index': 15, 'kind': 'navigate', 'target': 'https://6635101.fls.doubleclick.net/activityi;dc_pre=CIOz4I_O7JcDFdBvRwEdGdEmGg;src=6635101;type=homep0;cat=homep0;dc_lat=;dc_rdid=;tag_for_child_directed_treatment=;ord=9635298236263?', 'mark_ms': 2476.95, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}, {'index': 15, 'kind': 'navigate', 'target': 'https://6635101.fls.doubleclick.net/activityi;dc_pre=CIOz4I_O7JcDFdBvRwEdGdEmGg;src=6635101;type=homep0;cat=homep0;dc_lat=;dc_rdid=;tag_for_child_directed_treatment=;ord=9635298236263?', 'mark_ms': 2476.95, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF

```python
search_recommendations() -> list[SearchRecommendationsRow]
```
Suggest recommendations from GET /v3/stations/recommendations.
Returns SearchRecommendationsRow rows:
  version (str | None; raw version): '1.0'
  url (str | None; raw href): 'https://organization.api.npr.org/v3/stations/701'
  id (str | None; raw attributes.orgId): '701'
  id_2 (str | None; raw attributes.serviceId): 's870'
  attributes_network_name (str | None; raw attributes.network.name): 'RADIO IQ'
  attributes_network_usesInheritance (bool | None; raw attributes.network.usesInheritance): True
  id_3 (str | None; raw attributes.network.inheritingFrom): '698'
  id_4 (str | None; raw attributes.network.currentOrgId): '701'
  attributes_network_tier1_name (str | None; raw attributes.network.tier1.name): 'WVTF-FM'
  id_5 (str | None; raw attributes.network.tier1.id): '698'
  attributes_network_tier1_usesInheritance (bool | None; raw attributes.network.tier1.usesInheritance): False
  attributes_network_tier1_status (str | None; raw attributes.network.tier1.status): '1'
  attributes_network_tier1_tier2 (list | None; raw attributes.network.tier1.tier2): [{'name': 'WVTR-FM', 'id': '699', 'usesInheritance': True}, {'name': 'WVTU-FM', 'id': '700', 'usesInheritance': True}, {'name': 'WVTW-FM', 'id': '701', 'usesInheritance': True}, {'name': 'WISE-FM', 'id': '938', 'usesInheritance': True}, {'name': 'WLUR-FM', 'id': '1001', 'usesInheritance': True}, {'n
  attributes_eligibility_localization (str | None; raw attributes.eligibility.localization): 'Show everywhere'
  url_2 (None | str; raw attributes.eligibility.bundle): 'https://wvtf.plus.npr.org'
  attributes_eligibility_status (str | None; raw attributes.eligibility.status): '1'
  attributes_eligibility_nprOne (bool | None; raw attributes.eligibility.nprOne): True
  attributes_eligibility_donation (bool | None; raw attributes.eligibility.donation): True
  attributes_eligibility_musicOnly (bool | None; raw attributes.eligibility.musicOnly): False
  attributes_eligibility_format (str | None; raw attributes.eligibility.format): ''
  attributes_brand_band (str | None; raw attributes.brand.band): 'FM'
  attributes_brand_call (str | None; raw attributes.brand.call): 'WVTW'
  attributes_brand_frequency (str | None; raw attributes.brand.frequency): '88.5'
  attributes_brand_marketCity (str | None; raw attributes.brand.marketCity): 'Charlottesville'
  attributes_brand_marketState (str | None; raw attributes.brand.marketState): 'VA'
  attributes_brand_name (str | None; raw attributes.brand.name): 'RADIO IQ'
  attributes_brand_tagline (None; raw attributes.brand.tagline): None
  attributes_donationInfo_contactEmail (None | str; raw attributes.donationInfo.contactEmail): 'membership@vt.edu'
  attributes_donationInfo_confirmationMessage (None | str; raw attributes.donationInfo.confirmationMessage): 'Your donation to Radio IQ helps us continue serving communities across the Commonwealth of Virginia and nearby cities and towns in West Virginia, North Carolina and Tennessee.'
  attributes_streamsV2 (list | None; raw attributes.streamsV2): [{'title': 'RADIO IQ', 'id': 'st715', 'guid': '4fcf715d00f540b287f70ddad0a4ee3c', 'uid': '200095:698-4fcf715d00f5', 'urls': [{'rel': 'stream-mp3-audio', 'typeId': '10', 'content-type': 'audio/mp3', 'href': 'https://wvtf-ice2.streamguys1.com/radioiq-mp3-64', 'guid': '4fcf715d00f540b287f70ddad0a4ee3c'
  id_6 (str | None; raw attributes.guid): ''
  items (list | None; raw items): []
  links_brand (list | None; raw links.brand): [{'rel': 'homepage', 'content-type': 'text/html', 'href': 'http://www.radioiq.org'}, {'rel': 'logo', 'content-type': 'image/png', 'href': 'https://branding.npr.org/logo/service-logo/logo-Color-Logo-s870.png'}, {'rel': 'small-logo', 'content-type': 'image/png', 'href': 'https://branding.npr.org/logo/
  url_3 (list | None; raw links.donation): [{'rel': 'donation-page', 'content-type': 'text/html', 'typeId': '4', 'typeName': '', 'href': 'https://donate.npr.org?station=wvtf'}, {'rel': 'npr-donation-page', 'content-type': 'text/html', 'typeId': '101', 'typeName': '', 'href': 'https://donate.npr.org?station=wvtf'}]
  errors (list | None; raw errors): []
Observed UI action: [{'index': 11, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/api2/aframe', 'mark_ms': 2142.89, 'target_id': 'DC19DE39936BB193E335EB1F12AC7FF1'}]
