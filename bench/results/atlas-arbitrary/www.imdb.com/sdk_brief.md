```python
other_creative_info(input: dict) -> list[OtherCreativeInfoRow]
```
Other creative info from POST /.
input: other (body input); example {'adParameters': {'userAgent': 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36', 'pageType': 'home', 'subPageType': 'main'}, 'displayAdTargetingParameters': {'adLayout': 'home'}, 'webAdTargetingParameters': {'site': 'CONSUMER', 'url': 'https://w
Returns OtherCreativeInfoRow rows:
  name (str | None; raw name): 'inline20'
  creativeInfo_size_width (int | None; raw creativeInfo.size.width): 0
  creativeInfo_size_height (int | None; raw creativeInfo.size.height): 0
  description (str | None; raw creativeInfo.slotMarkup): '\n<style>\n@media only screen and (min-width : 641px) {\n.orientation_inline20_wrapper {\nwidth: 0px;\nheight: 0px;\n}\n}\n@media only screen and (max-width : 640px) {\n.orientation_inline20_wrapper {\nwidth: 100vw;\n}\n}\n</style>\n<!-- begin INLINE20 -->\n<div id="inline20_wrapper"\nclass="corner
  creativeInfo_isPremium (bool | None; raw creativeInfo.isPremium): False
  creativeInfo_isEligibleFor3pAd (bool | None; raw creativeInfo.isEligibleFor3pAd): False
  creativeInfo_isEligibleForRefresh (bool | None; raw creativeInfo.isEligibleForRefresh): False
  creativeInfo_aaxAdType (str | None; raw creativeInfo.aaxAdType): 'other'
  creativeInfo_dealType (None; raw creativeInfo.dealType): None
  creativeInfo_adProductType_name (str | None; raw creativeInfo.adProductType.name): 'blank'
  creativeInfo_adProductType_symbol (str | None; raw creativeInfo.adProductType.symbol): 'blk'
  creativeInfo_adProductType_grade (str | None; raw creativeInfo.adProductType.grade): 'STANDARD'
  id (None; raw creativeInfo.creativeId): None
  url (str | None; raw adFeedbackUrl): ''
  unservedOpportunityPixelUrl (None; raw unservedOpportunityPixelUrl): None
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.imdb.com/', 'mark_ms': 523.7, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 2, 'kind': 'navigate', 'target': 'https://www.imdb.com/', 'mark_ms': 523.7, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 4, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=ox-db5_rbd_n-inmobi_rx_gg_n-minuteMedia_ym_n-smaato_3lift_kg_n-mobilefuse_n-Seedtag_n-sharethrough_pm-db5_n-nativo_n-Rise_n-index_n-undertone_smrt_n-onetag&gdpr=0&gdpr_pd=1', 'mark_ms': 1828.7, 'target_id': 'ED5A98156EC6

```python
search_titles(q: str, ref_: str) -> list[SearchTitlesRow]
```
Search titles from GET /find/?q={q}&ref_={ref_}.
q: query (query q); example 'Heat 1995'
ref_: query (query ref_); example 'hm_nv_srb_sm'
Returns SearchTitlesRow rows:
  title (str | None; raw title): 'Find - IMDb'
  headings (list | None; raw headings): ['Search "heat 1995"', 'Titles', 'Heat', 'Thunderbolt', 'Undercover Heat', 'Caged Heat 3000', 'California Heat', 'Person', 'Heather Whitestone', 'Interests', 'More results', 'Advanced search']
  links (list | None; raw links): [{'text': 'Exact matches', 'href': 'https://www.imdb.com/find/?q=heat%201995&s=tt&exact=true&ref_=fn_ttl_ex'}, {'text': 'Heat', 'href': 'https://www.imdb.com/title/tt0113277/?ref_=fn_t_1'}, {'text': 'Thunderbolt', 'href': 'https://www.imdb.com/title/tt0114126/?ref_=fn_t_2'}, {'text': 'Undercover Hea
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Heat 1995 2h 50m R 76 Metascore 8.3 ( 823K ) Rate Mark as watched', '1995', '2h 50m', 'R', 'Thunderbolt 1995 1h 50m R 6.3 ( 11K ) Rate Mark as watched', '1h 50m', 'Undercover Heat 1995 1h 33m R 5.1 ( 997 ) Rate Mark as watched', '1h 33m', 'Caged Heat 3000 1995 1h 20m 3.5 ( 373 ) Rate Mark as watch
Observed UI action: [{'index': 72, 'kind': 'navigate', 'target': 'https://www.imdb.com/find/?q=Heat%201995&ref_=hm_nv_srb_sm', 'mark_ms': 7805.35, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 103, 'kind': 'navigate', 'target': 'https://www.imdb.com/find/?q=Heat%201995&ref_=hm_nv_srb_sm', 'mark_ms': 26793.65, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}]

```python
list_winners_widget(extensions: str, operationName: str, variables: str) -> list[ListWinnersWidgetRow]
```
List winners widget from GET /?extensions={extensions}&operationName={operationName}&variables={variables}.
extensions: query (query extensions); example '{"persistedQuery":{"sha256Hash":"59ef847e86b1ffced67becd90fedcc8b5205c2b97bc5d581d712d8b9fe72c820","version":1}}'
operationName: query (query operationName); example 'WinnersWidget'
variables: query (query variables); example '{"enableOverride":false,"locale":"en-US","numWinners":3}'
Returns ListWinnersWidgetRow rows:
  id (str | None; raw node.item.id): None
  title (str | None; raw node.item.titleText.text): None
  node_rank (int | None; raw node.rank): None
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=ox-db5_rbd_n-inmobi_rx_gg_n-minuteMedia_ym_n-smaato_3lift_kg_n-mobilefuse_n-Seedtag_n-sharethrough_pm-db5_n-nativo_n-Rise_n-index_n-undertone_smrt_n-onetag&gdpr=0&gdpr_pd=1', 'mark_ms': 1828.7, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 4, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=ox-db5_rbd_n-inmobi_rx_gg_n-minuteMedia_ym_n-smaato_3lift_kg_n-mobilefuse_n-Seedtag_n-sharethrough_pm-db5_n-nativo_n-Rise_n-index_n-undertone

```python
list_nav_bar_flyout_cta(extensions: str, operationName: str, variables: str) -> list[ListNavBarFlyoutCtaRow]
```
List nav bar flyout cta from GET /?extensions={extensions}&operationName={operationName}&variables={variables}.
extensions: query (query extensions); example '{"persistedQuery":{"sha256Hash":"2a375844cd5537a920b43e49cdc95896542dc46aa8429e66b407bbe8a749b9c0","version":1}}'
operationName: query (query operationName); example 'NavBarFlyoutCTA'
variables: query (query variables); example '{"isLoggedIn":false}'
Returns ListNavBarFlyoutCtaRow rows:
  id (str | None; raw entityId): None
  count (list | None; raw reactionsSummary.reactionSummaryGroups): None
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=ox-db5_rbd_n-inmobi_rx_gg_n-minuteMedia_ym_n-smaato_3lift_kg_n-mobilefuse_n-Seedtag_n-sharethrough_pm-db5_n-nativo_n-Rise_n-index_n-undertone_smrt_n-onetag&gdpr=0&gdpr_pd=1', 'mark_ms': 1828.7, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 4, 'kind': 'navigate', 'target': 'https://s.amazon-adsystem.com/iu3?cm3ppd=1&d=dtb-pub&csif=t&dl=ox-db5_rbd_n-inmobi_rx_gg_n-minuteMedia_ym_n-smaato_3lift_kg_n-mobilefuse_n-Seedtag_n-sharethrough_pm-db5_n-nativo_n-Rise_n-index_n-undertone

```python
search_titles_2(q: str, includeVideos: int) -> list[SearchTitles2Row]
```
Suggest titles from GET /suggestion/x/{path_3}?includeVideos={includeVideos}.
q: other (path path_3); example 'h.json'
includeVideos: query (query includeVideos); example '1'
Returns SearchTitles2Row rows:
  i_height (int | None; raw i.height): 1000
  url (str | None; raw i.imageUrl): 'https://m.media-amazon.com/images/M/MV5BNjZlMjFkODQtNjExNi00NWM1LTg3MGEtNmQ5YjEzNTMxYWFjXkEyXkFqcGc@._V1_.jpg'
  i_width (int | None; raw i.width): 675
  id (str | None; raw id): '/spotlight/'
  title (str | None; raw l): 'IMDb Spotlight'
  description (str | None; raw s): 'Discover diverse creators and explore heritage and identity celebrations'
  rank (int | None; raw rank): None
  id_2 (list | None; raw v): None
  count (int | None; raw vt): None
  q (str | None; raw q): None
  id_3 (str | None; raw qid): None
  date (str | None; raw tl): None
  date_2 (int | None; raw y): None
Observed UI action: [{'kind': 'input', 'target': 'INPUT Search IMDb q', 'page_url': 'https://www.imdb.com/', 'index': 58, 'mark_ms': 7222.51, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'kind': 'input', 'target': 'INPUT Search IMDb q', 'page_url': 'https://www.imdb.com/', 'index': 58, 'mark_ms': 7222.51, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}, {'index': 72, 'kind': 'navigate', 'target': 'https://www.imdb.com/find/?q=Heat%201995&ref_=hm_nv_srb_sm', 'mark_ms': 7805.35, 'target_id': 'ED5A98156EC619DA3B9F1B2EC19A14EC'}]
