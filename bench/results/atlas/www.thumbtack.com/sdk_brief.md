```python
search_instant_results(deprecate_spr: bool, ir_referrer: str, instant_result_id: int, instant_result_id_: int, instant_result_id__: int, filter: int) -> list[SearchInstantResultsRow]
```
Search instant results from GET /instant-results/?deprecate_spr={deprecate_spr}&ir_referrer={ir_referrer}&keyword_pk={keyword_pk}&search_bar_query_pk={search_bar_query_pk}&user_query_pk={user_query_pk}&zip_code={zip_code}.
deprecate_spr: query (query deprecate_spr); example 'true'
ir_referrer: other (query ir_referrer); example 'HOME_PAGE_SEARCH'
instant_result_id: id (query keyword_pk); example '102906937284094959'
instant_result_id_: id (query search_bar_query_pk); example '594583553105223681'
instant_result_id__: id (query user_query_pk); example '594583572254040065'
filter: filter (query zip_code); example '10203'
Returns SearchInstantResultsRow rows:
  title (str | None; raw title): 'Best Electricians near 10203 - Thumbtack'
  headings (list | None; raw headings): []
  links (list | None; raw links): [{'text': 'Explore Services', 'href': 'https://www.thumbtack.com/instant-results/?deprecate_spr=true&keyword_pk=102906937284094959&search_bar_query_pk=594583553105223681&zip_code=10203&ir_referrer=HOME_PAGE_SEARCH&user_query_pk=594583572254040065'}, {'text': 'Join as a pro', 'href': 'https://www.thu
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['No results to show.', 'Loading', 'You never pay to use Thumbtack: Get cost estimates, contact pros, and even book the job—all for no cost.', 'You’ll know how much your project costs even before booking a pro.', 'With access to 1M+ customer reviews and the pros’ work history, you’ll have all the in
Observed UI action: [{'index': 25, 'kind': 'navigate', 'target': 'https://www.thumbtack.com/instant-results/?deprecate_spr=true&keyword_pk=102906937284094959&search_bar_query_pk=594583553105223681&zip_code=10203&ir_referrer=HOME_PAGE_SEARCH&user_query_pk=594583572254040065', 'mark_ms': 23368.63, 'target_id': 'E5E10F45DD007C127997CFF57F2612C8'}]

```python
list_pro_response(input: dict) -> list[ListProResponseRow]
```
List pro response from POST /graphql.
input: other (body input); example {'searchFormAnswers': [], 'keywordPk': '102906937284094959', 'zipCode': '10203', 'projectPk': None, 'supportedSections': ['PRO_GROUP', 'MARKET_AVERAGES', 'PRICE_HIDING_UPSELL', 'HEADER', 'ERROR', 'NO_MORE_PROS', 'CATEGORY_NOT_SUPPORTED', 'PROJECT_PRICING', 'GUARANTEE', 'PRO_CURATION', 'NEAR_MATCH_PR
Returns ListProResponseRow rows:
  id (str | None; raw searchRequestPk): '594583573495144450'
  multimodalQueryPk (None; raw multimodalQueryPk): None
  multimodalDiagnosisPk (None; raw multimodalDiagnosisPk): None
  sprigSurveyGroup (str | None; raw sprigSurveyGroup): 'baseline'
  proListType (str | None; raw proListType): 'DEFAULT'
  id_2 (str | None; raw projectPk): '594583573496807431'
  id_3 (str | None; raw categoryPk): '122769389996753250'
  categoryMetaType (int | None; raw categoryMetaType): 1
  paginationCta (None; raw paginationCta): None
  isOpinionated (bool | None; raw isOpinionated): True
  isOpinionatedV2 (bool | None; raw isOpinionatedV2): True
  isInMvp (bool | None; raw isInMvp): True
  viewTrackingData_eventType (str | None; raw viewTrackingData.eventType): 'pro list/instant results view'
  viewTrackingData_kvPairsJSON (str | None; raw viewTrackingData.kvPairsJSON): '{"categoryPK":"122769389996753250","searchRequestPK":"594583573495144450","numberOfServicesReturned":4,"initialPageLoad":true,"services":[{"rank":1,"servicePK":"488555431776854021","hasReview":true,"rating":4.651162790697675,"isOnline":false,"isTopPro":false,"isInstantBook":false},{"rank":2,"servic
  viewTrackingData___typename (str | None; raw viewTrackingData.__typename): 'TrackingData'
  viewTrackingDataV2_clientEventsV1Base64 (str | None; raw viewTrackingDataV2.clientEventsV1Base64): 'kgLdAQoCCAESOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgwAkiBwPCrvdOYoAhYgcCBgfbSmKAIGAEgATAEShcIhcCWobrS7OMGEAEYASVT1pRAKABIAEopCIiAhfTElbiGCBACGAEljuOYQCgAONyIAUIMc2VydmljZSBjYWxsSAFKJwiYgN+C7r7f7AUQAxgBJZ8xnEAoADgAQgxzZXJ2aWNlIGNhbGxIAUoXCIGA1unxwfD4BxAEGAElAACgQCgASAFSDAiCwNf7wdOYoAgQAVg
  viewTrackingDataV2___typename (str | None; raw viewTrackingDataV2.__typename): 'TrackingDataV2'
  priceHidingUpsellStickyFooter (None; raw priceHidingUpsellStickyFooter): None
  isInMcplGuidanceExperiment (bool | None; raw isInMcplGuidanceExperiment): False
  sections (list | None; raw sections): [{'clientId': '-proList-sections-clientId-headerSection', 'pageNumber': 1, 'titleV3': {'segments': [{'text': 'Matching electricians', 'url': None, 'color': None, 'colorV2': None, 'emphasis': ['BOLD'], 'clickAction': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'Formatt
  id_4 (str | None; raw projectDetails.searchFormId): '574708616684986382'
  projectDetails_categorySelector (None; raw projectDetails.categorySelector): None
  projectDetails_headerDismissTrackingData_eventType (str | None; raw projectDetails.headerDismissTrackingData.eventType): 'pro list/project details header dismiss'
  projectDetails_headerDismissTrackingData_kvPairsJSON (str | None; raw projectDetails.headerDismissTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","numFilters":6,"keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250"}'
  projectDetails_headerDismissTrackingData___typename (str | None; raw projectDetails.headerDismissTrackingData.__typename): 'TrackingData'
  projectDetails_hideHeaderFilters (bool | None; raw projectDetails.hideHeaderFilters): True
  projectDetails_questions (list | None; raw projectDetails.questions): [{'tag': None, 'skipCta': {'text': 'Skip', 'clickTrackingData': {'eventType': 'pro list/project details filter skip', 'kvPairsJSON': '{"zipCode":"10203","searchRequestPk":"594583573495144450","questionPk":"70311","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"12
  projectDetails_sidebar_viewTrackingData_eventType (str | None; raw projectDetails.sidebar.viewTrackingData.eventType): 'pro list/project details view'
  projectDetails_sidebar_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.viewTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","numFilters":6,"keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_SIDEBAR","eventCategoryPk":"122769389996753250"}'
  projectDetails_sidebar_viewTrackingData___typename (str | None; raw projectDetails.sidebar.viewTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_text (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.text): 'Reset filters'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData_eventType (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.clickTrackingData.eventType): 'pro list/project details reset cta click'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_SIDEBAR","eventCategoryPk":"122769389996753250","isInOSLExpansion":true}'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingDataV2 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.clickTrackingDataV2): None
  url (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.redirectUrl): None
  projectDetails_sidebar_resetCtaWithConfirmation_cta_size (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.size): None
  projectDetails_sidebar_resetCtaWithConfirmation_cta_theme (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.theme): 'LINK'
  projectDetails_sidebar_resetCtaWithConfirmation_cta_themeV2 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.themeV2): None
  projectDetails_sidebar_resetCtaWithConfirmation_cta_leftIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.leftIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_cta_rightIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.rightIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_cta___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.cta.__typename): 'Cta'
  description (list | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.heading.segments): [{'text': 'Reset all filters?', 'emphasis': ['BOLD'], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_heading___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.heading.__typename): 'FormattedText'
  description_2 (list | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.subheading.segments): [{'text': 'If you reset your filters, you’ll need to start over and select new ones.', 'emphasis': [], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_subheading___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.subheading.__typename): 'FormattedText'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_text (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.text): 'Reset filters'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_eventType (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.eventType): 'search form/reset confirmation modal cta click'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","clickAction":"RESET","ctaText":"Reset filters","isInOSLExpansion":true}'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.clickTrackingDataV2.clientEventsV1Base64): 'ggJSCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCINUmVzZXQgZmlsdGVycw=='
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_2 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.redirectUrl): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_size (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.size): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_theme (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.theme): 'PRIMARY_BUTTON'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_themeV2 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.themeV2): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_leftIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.leftIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_rightIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.rightIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.confirm.__typename): 'Cta'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_text (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.text): 'Never mind'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_eventType (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.eventType): 'search form/reset confirmation modal cta click'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","clickAction":"DISMISS","ctaText":"Never mind","isInOSLExpansion":true}'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.clickTrackingDataV2.clientEventsV1Base64): 'ggJPCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCIKTmV2ZXIgbWluZA=='
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_3 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.redirectUrl): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_size (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.size): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_theme (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.theme): 'SECONDARY_BUTTON'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_themeV2 (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.themeV2): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_leftIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.leftIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_rightIcon (None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.rightIcon): None
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.decline.__typename): 'Cta'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData_eventType (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.viewTrackingData.eventType): 'search form/reset confirmation modal view'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.viewTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","isInOSLExpansion":true}'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.viewTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.viewTrackingDataV2.clientEventsV1Base64): 'ggJBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg='
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingDataV2___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.viewTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData_eventType (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.dismissTrackingData.eventType): 'search form/reset confirmation modal dismiss'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData_kvPairsJSON (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.dismissTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","isInOSLExpansion":true}'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.dismissTrackingData.__typename): 'TrackingData'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.dismissTrackingDataV2.clientEventsV1Base64): 'ggJBCgIIAho7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg='
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.dismissTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_sidebar_resetCtaWithConfirmation_confirmation___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.confirmation.__typename): 'SearchFormConfirmation'
  projectDetails_sidebar_resetCtaWithConfirmation___typename (str | None; raw projectDetails.sidebar.resetCtaWithConfirmation.__typename): 'SearchFormConfirmationCta'
  description_3 (list | None; raw projectDetails.sidebar.title.segments): [{'text': 'Electrical and Wiring Repair', 'emphasis': ['BOLD'], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  title (str | None; raw projectDetails.sidebar.title.__typename): 'FormattedText'
  projectDetails_sidebar_subtitle (None; raw projectDetails.sidebar.subtitle): None
  title_2 (None; raw projectDetails.sidebar.moreFiltersTitle): None
  description_4 (None; raw projectDetails.sidebar.moreFiltersSubtitle): None
  projectDetails_sidebar_categorySelector (None; raw projectDetails.sidebar.categorySelector): None
  projectDetails_sidebar_projectPricingModal (None; raw projectDetails.sidebar.projectPricingModal): None
  projectDetails_sidebar___typename (str | None; raw projectDetails.sidebar.__typename): 'ProListSidebar'
  projectDetails_modalCta (None; raw projectDetails.modalCta): None
  projectDetails_modal_resetCtaWithConfirmation_cta_text (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.text): 'Reset filters'
  projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData_eventType (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.clickTrackingData.eventType): 'pro list/project details reset cta click'
  projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_MODAL","eventCategoryPk":"122769389996753250","isInOSLExpansion":true}'
  projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingDataV2 (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.clickTrackingDataV2): None
  url_4 (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.redirectUrl): None
  projectDetails_modal_resetCtaWithConfirmation_cta_size (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.size): None
  projectDetails_modal_resetCtaWithConfirmation_cta_theme (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.theme): 'LINK'
  projectDetails_modal_resetCtaWithConfirmation_cta_themeV2 (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.themeV2): None
  projectDetails_modal_resetCtaWithConfirmation_cta_leftIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.leftIcon): None
  projectDetails_modal_resetCtaWithConfirmation_cta_rightIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.cta.rightIcon): None
  projectDetails_modal_resetCtaWithConfirmation_cta___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.cta.__typename): 'Cta'
  description_5 (list | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.heading.segments): [{'text': 'Reset all filters?', 'emphasis': ['BOLD'], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_modal_resetCtaWithConfirmation_confirmation_heading___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.heading.__typename): 'FormattedText'
  description_6 (list | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.subheading.segments): [{'text': 'If you reset your filters, you’ll need to start over and select new ones.', 'emphasis': [], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_modal_resetCtaWithConfirmation_confirmation_subheading___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.subheading.__typename): 'FormattedText'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_text (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.text): 'Reset filters'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_eventType (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.eventType): 'search form/reset confirmation modal cta click'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","clickAction":"RESET","ctaText":"Reset filters","isInOSLExpansion":true}'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.clickTrackingData.__typename): 'TrackingData'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.clickTrackingDataV2.clientEventsV1Base64): 'ggJSCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCINUmVzZXQgZmlsdGVycw=='
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_5 (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.redirectUrl): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_size (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.size): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_theme (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.theme): 'PRIMARY_BUTTON'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_themeV2 (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.themeV2): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_leftIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.leftIcon): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_rightIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.rightIcon): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.confirm.__typename): 'Cta'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_text (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.text): 'Never mind'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_eventType (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.eventType): 'search form/reset confirmation modal cta click'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","clickAction":"DISMISS","ctaText":"Never mind","isInOSLExpansion":true}'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.clickTrackingData.__typename): 'TrackingData'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.clickTrackingDataV2.clientEventsV1Base64): 'ggJPCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCIKTmV2ZXIgbWluZA=='
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_6 (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.redirectUrl): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_size (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.size): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_theme (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.theme): 'SECONDARY_BUTTON'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_themeV2 (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.themeV2): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_leftIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.leftIcon): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_rightIcon (None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.rightIcon): None
  projectDetails_modal_resetCtaWithConfirmation_confirmation_decline___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.decline.__typename): 'Cta'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData_eventType (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.viewTrackingData.eventType): 'search form/reset confirmation modal view'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.viewTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","isInOSLExpansion":true}'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.viewTrackingData.__typename): 'TrackingData'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.viewTrackingDataV2.clientEventsV1Base64): 'ggJBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg='
  projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingDataV2___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.viewTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData_eventType (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.dismissTrackingData.eventType): 'search form/reset confirmation modal dismiss'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.dismissTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","eventCategoryPk":"122769389996753250","surfaceArea":"PRO_LIST","isInOSLExpansion":true}'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.dismissTrackingData.__typename): 'TrackingData'
  projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.dismissTrackingDataV2.clientEventsV1Base64): 'ggJBCgIIAho7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg='
  projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.dismissTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_modal_resetCtaWithConfirmation_confirmation___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.confirmation.__typename): 'SearchFormConfirmation'
  projectDetails_modal_resetCtaWithConfirmation___typename (str | None; raw projectDetails.modal.resetCtaWithConfirmation.__typename): 'SearchFormConfirmationCta'
  description_7 (list | None; raw projectDetails.modal.title.segments): [{'text': 'Filters', 'emphasis': ['BOLD'], 'url': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_modal_title___typename (str | None; raw projectDetails.modal.title.__typename): 'FormattedText'
  description_8 (list | None; raw projectDetails.modal.subtitle.segments): [{'text': 'We’ll recommend top pros who match these filters.', 'emphasis': [], 'url': None, 'color': 'BLACK300', 'colorV2': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_modal_subtitle___typename (str | None; raw projectDetails.modal.subtitle.__typename): 'FormattedText'
  title_3 (str | None; raw projectDetails.modal.footerCta.text): 'Save'
  projectDetails_modal_footerCta_clickTrackingData_eventType (str | None; raw projectDetails.modal.footerCta.clickTrackingData.eventType): 'pro list/project details update cta click'
  projectDetails_modal_footerCta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.footerCta.clickTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_MODAL","eventCategoryPk":"122769389996753250"}'
  projectDetails_modal_footerCta_clickTrackingData___typename (str | None; raw projectDetails.modal.footerCta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_modal_footerCta_clickTrackingDataV2 (None; raw projectDetails.modal.footerCta.clickTrackingDataV2): None
  url_7 (None; raw projectDetails.modal.footerCta.redirectUrl): None
  projectDetails_modal_footerCta_size (None; raw projectDetails.modal.footerCta.size): None
  projectDetails_modal_footerCta_theme (None; raw projectDetails.modal.footerCta.theme): None
  projectDetails_modal_footerCta_themeV2 (None; raw projectDetails.modal.footerCta.themeV2): None
  projectDetails_modal_footerCta_leftIcon (None; raw projectDetails.modal.footerCta.leftIcon): None
  projectDetails_modal_footerCta_rightIcon (None; raw projectDetails.modal.footerCta.rightIcon): None
  projectDetails_modal_footerCta___typename (str | None; raw projectDetails.modal.footerCta.__typename): 'Cta'
  projectDetails_modal_viewTrackingData_eventType (str | None; raw projectDetails.modal.viewTrackingData.eventType): 'pro list/project details view'
  projectDetails_modal_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.viewTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","numFilters":6,"keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_MODAL","eventCategoryPk":"122769389996753250"}'
  projectDetails_modal_viewTrackingData___typename (str | None; raw projectDetails.modal.viewTrackingData.__typename): 'TrackingData'
  projectDetails_modal_dismissTrackingData_eventType (str | None; raw projectDetails.modal.dismissTrackingData.eventType): 'pro list/project details dismiss'
  projectDetails_modal_dismissTrackingData_kvPairsJSON (str | None; raw projectDetails.modal.dismissTrackingData.kvPairsJSON): '{"zipCode":"10203","searchRequestPk":"594583573495144450","keywordPk":"102906937284094959","projectPk":"594583573496807431","clientSource":"WEB_MODAL","eventCategoryPk":"122769389996753250"}'
  projectDetails_modal_dismissTrackingData___typename (str | None; raw projectDetails.modal.dismissTrackingData.__typename): 'TrackingData'
  title_4 (None; raw projectDetails.modal.moreFiltersTitle): None
  description_9 (None; raw projectDetails.modal.moreFiltersSubtitle): None
  projectDetails_modal___typename (str | None; raw projectDetails.modal.__typename): 'ProListProjectDetailsModal'
  projectDetails_clarifyingQuestionsModal_questions (list | None; raw projectDetails.clarifyingQuestionsModal.questions): [{'question': {'id': 'categoryDisambiguation', 'question': 'Based on your search, we think this is the best match', 'label': 'Other possible matches', 'singleSelect': {'options': [{'id': '122769389996753250', 'label': 'Electrical and wiring repair', 'labelV2': {'segments': [{'text': 'Electrical and 
  projectDetails_clarifyingQuestionsModal_backButtonCta_text (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.text): 'Back'
  projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData_eventType (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.clickTrackingData.eventType): 'clarifying questions/modal back cta click'
  projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.clickTrackingData.kvPairsJSON): '{"categoryPk":122769389996753250,"keywordPk":102906937284094959,"zipCode":"10203","bucket":"","source":"HOME_PAGE_SEARCH","questionId":0,"eventCategoryPk":"122769389996753250"}'
  projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData___typename (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.clickTrackingDataV2.clientEventsV1Base64): 'ogJTCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAE='
  projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingDataV2___typename (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_8 (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.redirectUrl): None
  projectDetails_clarifyingQuestionsModal_backButtonCta_size (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.size): None
  projectDetails_clarifyingQuestionsModal_backButtonCta_theme (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.theme): None
  projectDetails_clarifyingQuestionsModal_backButtonCta_themeV2 (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.themeV2): None
  projectDetails_clarifyingQuestionsModal_backButtonCta_leftIcon (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.leftIcon): None
  projectDetails_clarifyingQuestionsModal_backButtonCta_rightIcon (None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.rightIcon): None
  projectDetails_clarifyingQuestionsModal_backButtonCta___typename (str | None; raw projectDetails.clarifyingQuestionsModal.backButtonCta.__typename): 'Cta'
  title_5 (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.text): 'Next'
  projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData_eventType (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.clickTrackingData.eventType): 'clarifying questions/modal next cta click'
  projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.clickTrackingData.kvPairsJSON): '{"categoryPk":122769389996753250,"keywordPk":102906937284094959,"zipCode":"10203","bucket":"","source":"HOME_PAGE_SEARCH","questionId":0,"eventCategoryPk":"122769389996753250","referringScreen":"CLARIFYING_QUESTIONS"}'
  projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData___typename (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.clickTrackingDataV2.clientEventsV1Base64): 'ogJVCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAF4Aw=='
  projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingDataV2___typename (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_9 (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.redirectUrl): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta_size (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.size): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta_theme (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.theme): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta_themeV2 (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.themeV2): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta_leftIcon (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.leftIcon): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta_rightIcon (None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.rightIcon): None
  projectDetails_clarifyingQuestionsModal_nextButtonCta___typename (str | None; raw projectDetails.clarifyingQuestionsModal.nextButtonCta.__typename): 'Cta'
  projectDetails_clarifyingQuestionsModal_banner (None; raw projectDetails.clarifyingQuestionsModal.banner): None
  projectDetails_clarifyingQuestionsModal_viewTrackingData_eventType (str | None; raw projectDetails.clarifyingQuestionsModal.viewTrackingData.eventType): 'clarifying questions/modal view'
  projectDetails_clarifyingQuestionsModal_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.clarifyingQuestionsModal.viewTrackingData.kvPairsJSON): '{"categoryPk":122769389996753250,"keywordPk":102906937284094959,"zipCode":"10203","bucket":"","source":"HOME_PAGE_SEARCH","eventCategoryPk":"122769389996753250","userQueryPk":"594583572254040065","numQuestionsEligible":4}'
  projectDetails_clarifyingQuestionsModal_viewTrackingData___typename (str | None; raw projectDetails.clarifyingQuestionsModal.viewTrackingData.__typename): 'TrackingData'
  projectDetails_clarifyingQuestionsModal_dismissTrackingData_eventType (str | None; raw projectDetails.clarifyingQuestionsModal.dismissTrackingData.eventType): 'clarifying questions/modal dismiss'
  projectDetails_clarifyingQuestionsModal_dismissTrackingData_kvPairsJSON (str | None; raw projectDetails.clarifyingQuestionsModal.dismissTrackingData.kvPairsJSON): '{"categoryPk":122769389996753250,"keywordPk":102906937284094959,"zipCode":"10203","bucket":"","source":"HOME_PAGE_SEARCH","element":"UNKNOWN","eventCategoryPk":"122769389996753250","userQueryPk":"594583572254040065"}'
  projectDetails_clarifyingQuestionsModal_dismissTrackingData___typename (str | None; raw projectDetails.clarifyingQuestionsModal.dismissTrackingData.__typename): 'TrackingData'
  projectDetails_clarifyingQuestionsModal_completeTrackingData_eventType (str | None; raw projectDetails.clarifyingQuestionsModal.completeTrackingData.eventType): 'clarifying questions/modal complete'
  projectDetails_clarifyingQuestionsModal_completeTrackingData_kvPairsJSON (str | None; raw projectDetails.clarifyingQuestionsModal.completeTrackingData.kvPairsJSON): '{"eventCategoryPk":"122769389996753250","keywordPk":"102906937284094959","zipCode":"10203","projectPk":"594583573496807431","searchRequestPk":"594583573495144450","numQuestionsEligible":4,"userQueryPk":"594583572254040065"}'
  projectDetails_clarifyingQuestionsModal_completeTrackingData___typename (str | None; raw projectDetails.clarifyingQuestionsModal.completeTrackingData.__typename): 'TrackingData'
  projectDetails_clarifyingQuestionsModal___typename (str | None; raw projectDetails.clarifyingQuestionsModal.__typename): 'ProListClarifyingQuestionsModal'
  projectDetails_headerText (None; raw projectDetails.headerText): None
  projectDetails_categoryName (str | None; raw projectDetails.categoryName): 'Electrical and Wiring Repair'
  description_10 (list | None; raw projectDetails.headerNavigationText.segments): [{'text': 'Electrical and Wiring Repair', 'url': None, 'color': 'BLACK', 'colorV2': None, 'emphasis': ['BOLD'], 'clickAction': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_headerNavigationText___typename (str | None; raw projectDetails.headerNavigationText.__typename): 'FormattedText'
  url_10 (list | None; raw projectDetails.headerNavigationAction.segments): [{'text': 'Change search', 'url': None, 'color': 'BLUE', 'colorV2': None, 'emphasis': [], 'clickAction': 'OPEN_CATEGORY_RECOVERY_MODAL', 'clickTrackingData': {'eventType': 'clarifying questions/change search cta click', 'kvPairsJSON': '{"searchBarQueryPk":"594583553105223681","userQueryPk":"59458357
  projectDetails_headerNavigationAction___typename (str | None; raw projectDetails.headerNavigationAction.__typename): 'FormattedText'
  id_5 (str | None; raw projectDetails.categoryRecovery.question.id): '11000'
  title_6 (str | None; raw projectDetails.categoryRecovery.question.label): ''
  description_11 (str | None; raw projectDetails.categoryRecovery.question.question): 'Try sharing new details about your project.'
  projectDetails_categoryRecovery_question_textBox_placeholder (None; raw projectDetails.categoryRecovery.question.textBox.placeholder): None
  projectDetails_categoryRecovery_question_textBox_value (str | None; raw projectDetails.categoryRecovery.question.textBox.value): 'Electricians'
  projectDetails_categoryRecovery_question_textBox_keyboardType (None; raw projectDetails.categoryRecovery.question.textBox.keyboardType): None
  count (int | None; raw projectDetails.categoryRecovery.question.textBox.validator.minLength): 10
  count_2 (int | None; raw projectDetails.categoryRecovery.question.textBox.validator.maxLength): 200
  projectDetails_categoryRecovery_question_textBox_validator___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.validator.__typename): 'TextBoxValidator'
  projectDetails_categoryRecovery_question_textBox_viewTrackingData_eventType (str | None; raw projectDetails.categoryRecovery.question.textBox.viewTrackingData.eventType): 'pro list/category recovery page view'
  projectDetails_categoryRecovery_question_textBox_viewTrackingData_kvPairsJSON (str | None; raw projectDetails.categoryRecovery.question.textBox.viewTrackingData.kvPairsJSON): '{"searchBarQueryPk":"594583553105223681","userQueryPk":"594583572254040065"}'
  projectDetails_categoryRecovery_question_textBox_viewTrackingData___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.viewTrackingData.__typename): 'TrackingData'
  projectDetails_categoryRecovery_question_textBox_viewTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.categoryRecovery.question.textBox.viewTrackingDataV2.clientEventsV1Base64): '6glBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg='
  projectDetails_categoryRecovery_question_textBox_viewTrackingDataV2___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.viewTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_categoryRecovery_question_textBox_changeTrackingData_eventType (str | None; raw projectDetails.categoryRecovery.question.textBox.changeTrackingData.eventType): 'pro list/category recovery edit text'
  projectDetails_categoryRecovery_question_textBox_changeTrackingData_kvPairsJSON (str | None; raw projectDetails.categoryRecovery.question.textBox.changeTrackingData.kvPairsJSON): '{"searchBarQueryPk":"594583553105223681","userQueryPk":"594583572254040065"}'
  projectDetails_categoryRecovery_question_textBox_changeTrackingData___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.changeTrackingData.__typename): 'TrackingData'
  projectDetails_categoryRecovery_question_textBox_changeTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.categoryRecovery.question.textBox.changeTrackingDataV2.clientEventsV1Base64): '6glDCgIIBxACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCA=='
  projectDetails_categoryRecovery_question_textBox_changeTrackingDataV2___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.changeTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_categoryRecovery_question_textBox___typename (str | None; raw projectDetails.categoryRecovery.question.textBox.__typename): 'TextBox'
  projectDetails_categoryRecovery_question_clearTextCta_text (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.text): 'Clear'
  projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData_eventType (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.clickTrackingData.eventType): 'pro list/category recovery clear text'
  projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.clickTrackingData.kvPairsJSON): '{"searchBarQueryPk":"594583553105223681","userQueryPk":"594583572254040065"}'
  projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData___typename (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_categoryRecovery_question_clearTextCta_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.clickTrackingDataV2.clientEventsV1Base64): '6glDCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCA=='
  projectDetails_categoryRecovery_question_clearTextCta_clickTrackingDataV2___typename (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.clickTrackingDataV2.__typename): 'TrackingDataV2'
  url_11 (None; raw projectDetails.categoryRecovery.question.clearTextCta.redirectUrl): None
  projectDetails_categoryRecovery_question_clearTextCta_size (None; raw projectDetails.categoryRecovery.question.clearTextCta.size): None
  projectDetails_categoryRecovery_question_clearTextCta_theme (None; raw projectDetails.categoryRecovery.question.clearTextCta.theme): None
  projectDetails_categoryRecovery_question_clearTextCta_themeV2 (None; raw projectDetails.categoryRecovery.question.clearTextCta.themeV2): None
  projectDetails_categoryRecovery_question_clearTextCta_leftIcon (None; raw projectDetails.categoryRecovery.question.clearTextCta.leftIcon): None
  projectDetails_categoryRecovery_question_clearTextCta_rightIcon (None; raw projectDetails.categoryRecovery.question.clearTextCta.rightIcon): None
  projectDetails_categoryRecovery_question_clearTextCta___typename (str | None; raw projectDetails.categoryRecovery.question.clearTextCta.__typename): 'Cta'
  projectDetails_categoryRecovery_question_isMultiLine (None; raw projectDetails.categoryRecovery.question.isMultiLine): None
  projectDetails_categoryRecovery_question___typename (str | None; raw projectDetails.categoryRecovery.question.__typename): 'SearchFormTextBoxQuestion'
  projectDetails_categoryRecovery_cta_text (str | None; raw projectDetails.categoryRecovery.cta.text): 'Next'
  projectDetails_categoryRecovery_cta_clickTrackingData_eventType (str | None; raw projectDetails.categoryRecovery.cta.clickTrackingData.eventType): 'clarifying questions/modal next cta click'
  projectDetails_categoryRecovery_cta_clickTrackingData_kvPairsJSON (str | None; raw projectDetails.categoryRecovery.cta.clickTrackingData.kvPairsJSON): '{"categoryPk":122769389996753250,"keywordPk":102906937284094959,"zipCode":"10203","bucket":"","source":"HOME_PAGE_SEARCH","questionId":0,"eventCategoryPk":"122769389996753250","referringScreen":"CATEGORY_RECOVERY"}'
  projectDetails_categoryRecovery_cta_clickTrackingData___typename (str | None; raw projectDetails.categoryRecovery.cta.clickTrackingData.__typename): 'TrackingData'
  projectDetails_categoryRecovery_cta_clickTrackingDataV2_clientEventsV1Base64 (str | None; raw projectDetails.categoryRecovery.cta.clickTrackingDataV2.clientEventsV1Base64): 'ogJFCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCHgC'
  projectDetails_categoryRecovery_cta_clickTrackingDataV2___typename (str | None; raw projectDetails.categoryRecovery.cta.clickTrackingDataV2.__typename): 'TrackingDataV2'
  projectDetails_categoryRecovery_cta_redirectUrl (None; raw projectDetails.categoryRecovery.cta.redirectUrl): None
  projectDetails_categoryRecovery_cta_size (None; raw projectDetails.categoryRecovery.cta.size): None
  projectDetails_categoryRecovery_cta_theme (None; raw projectDetails.categoryRecovery.cta.theme): None
  projectDetails_categoryRecovery_cta_themeV2 (None; raw projectDetails.categoryRecovery.cta.themeV2): None
  projectDetails_categoryRecovery_cta_leftIcon (None; raw projectDetails.categoryRecovery.cta.leftIcon): None
  projectDetails_categoryRecovery_cta_rightIcon (None; raw projectDetails.categoryRecovery.cta.rightIcon): None
  projectDetails_categoryRecovery_cta___typename (str | None; raw projectDetails.categoryRecovery.cta.__typename): 'Cta'
  projectDetails_categoryRecovery_skipCta (None; raw projectDetails.categoryRecovery.skipCta): None
  projectDetails_categoryRecovery_questionEyebrow (None; raw projectDetails.categoryRecovery.questionEyebrow): None
  description_12 (list | None; raw projectDetails.categoryRecovery.questionSubtitle.segments): [{'text': 'Edit your original search and help us find the right pros for you.', 'emphasis': [], 'url': None, 'color': None, 'tokenId': None, 'clickTrackingData': None, 'clickTrackingDataV2': None, '__typename': 'FormattedTextSegment'}]
  projectDetails_categoryRecovery_questionSubtitle___typename (str | None; raw projectDetails.categoryRecovery.questionSubtitle.__typename): 'FormattedText'
  projectDetails_categoryRecovery___typename (str | None; raw projectDetails.categoryRecovery.__typename): 'ProListQuestion'
  projectDetails___typename (str | None; raw projectDetails.__typename): 'ProListProjectDetails'
  id_6 (str | None; raw inputToken): '{"proListType":"DEFAULT","keywordPk":"102906937284094959","categoryPk":"122769389996753250","projectPk":"594583573496807431","requestPk":"594583573495144450","zipCode":"10203","searchFormId":"574708616684986382","searchFormAnswers":[{"questionID":"462400980449918976","textAnswers":["10203"]}],"proL
  isPlToRfQuickConnect (None; raw isPlToRfQuickConnect): None
  pushpinStyle (bool | None; raw pushpinStyle): False
  matchExplanationsProList (None; raw matchExplanationsProList): None
  stickyHeaderCta (None; raw stickyHeaderCta): None
  field__typename (str | None; raw __typename): 'ProListResponse'
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://a20611073899.cdn.optimizely.com/client_storage/a20611073899.html', 'mark_ms': 688.23, 'target_id': 'E5E10F45DD007C127997CFF57F2612C8'}, {'index': 2, 'kind': 'navigate', 'target': 'https://a20611073899.cdn.optimizely.com/client_storage/a20611073899.html', 'mark_ms': 688.23, 'target_id': 'E5E10F45DD007C127997CFF57F2612C8'}, {'index': 2, 'kind': 'navigate', 'target': 'https://a20611073899.cdn.optimizely.com/client_storage/a20611073899.html', 'mark_ms': 688.23, 'target_id': 'E5E10F45DD007C127997CFF57F2612C8'}]

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'Thumbtack | Care for Your Home | Find Local Pros & Reviews'
  headings (list | None; raw headings): ['For everything home could be.', 'For everything home could be.', 'Skip the search and book instead', 'See your price before you book', 'Pick a day and time', 'Get matched with a top-rated, background-checked pro', 'Choose a service', 'Explore more projects.', 'Powering home projects everywhere.', 
  links (list | None; raw links): [{'text': 'Explore', 'href': 'https://www.thumbtack.com/'}, {'text': 'Join as a pro', 'href': 'https://www.thumbtack.com/pro'}, {'text': 'Log in', 'href': 'https://www.thumbtack.com/login'}, {'text': 'Sign up', 'href': 'https://www.thumbtack.com/register'}, {'text': 'Home', 'href': 'https://www.thum
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Find local pros for repairs, upgrades, and projects big or small — all in one place.', 'No calls or text until you message a pro.', '4.9 from 15M+ reviews', '300K+ local pros', '100M+ home projects', 'Share your job details, see your price up front, and we’ll match you with a top-rated pro.', 'See
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.thumbtack.com/', 'mark_ms': 60.96, 'target_id': 'E5E10F45DD007C127997CFF57F2612C8'}]
