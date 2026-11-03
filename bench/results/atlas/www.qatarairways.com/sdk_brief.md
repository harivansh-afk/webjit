```python
detail_help(help_id: str) -> list[DetailHelpRow]
```
Detail help from GET /en-us/help.html?iid={iid}.
help_id: id (query iid); example 'ALL75199970'
Returns DetailHelpRow rows:
  title (str | None; raw title): 'We’re here to help you | Qatar Airways'
  headings (list | None; raw headings): ['How can we help?', 'How can we help?', 'How can we help?', 'How can we help?', 'More for your trip', 'How much can I carry?', 'More for your trip', 'How much can I carry?', 'Explore our special services', 'Frequently asked questions', 'Additional requests', 'Get in touch with us', 'Help for hard-o
  links (list | None; raw links): [{'text': 'Log in', 'href': 'https://www.qatarairways.com/en-us/Privilege-Club/login.html?resource=https://www.qatarairways.com/en-us/help.html&iid=ALL17712320'}, {'text': 'Join now', 'href': 'https://www.qatarairways.com/en-us/Privilege-Club/signup/privilege-club-sign-up.html?iid=ALL49392480'}, {'t
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Earn Avios on every booking', 'Enjoy award flights & upgrades', 'Pay with Cash + Avios & save', 'Access Starlink Wi-Fi on board', 'Amplify your balance when flying with Qatar Airways, oneworld® airlines and partner airlines', 'Spend Avios on trips across the globe or an upgrade to Business Class o
Observed UI action: [{'index': 15, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/help.html?iid=ALL75199970', 'mark_ms': 19098.7, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]

```python
detail_content(path_2: str) -> list[DetailContentRow]
```
Detail content from GET /en-us/{path_2}.
path_2: other (path path_2); example 'homepage.html'
Returns DetailContentRow rows:
  title (str | None; raw title): 'Book Flights - Book & Fly from United States | Qatar Airways'
  headings (list | None; raw headings): ["World's Best Onboard Wi-Fi", "World's Best Onboard Wi-Fi", "World's Best Onboard Wi-Fi", "World's Best Onboard Wi-Fi", 'Continue planning your journey', "Go where it's happening", "Go where it's happening", "Go where it's happening", "Go where it's happening", 'Here are some options to support you
  links (list | None; raw links): [{'text': 'Discover Starlink', 'href': 'https://www.qatarairways.com/en-us/onboard/connectivity.html?iid=ALL32451830'}, {'text': 'Find great fares', 'href': 'https://www.qatarairways.com/en-us/offers.html?iid=US14347220'}, {'text': 'Find your rental', 'href': 'https://www.qatarairways.com/en/Privile
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Honored to be the first airline to ever receive this award', 'Pick up where you left off – book your trip now.', 'Explore our offers', 'Collect Avios on Turo', 'Where will you go next?', 'Experience more on a Qatar stopover', 'Return', 'One way', 'Economy', 'Premium', '*Terms and conditions apply:
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/homepage.html', 'mark_ms': 31.42, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/sitemap.html', 'mark_ms': 52346.01, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]

```python
list_qrweb(qrweb: str) -> list[ListQrwebRow]
```
List qrweb from GET /qr/qrweb/{path_3}.
qrweb: other (path path_3); example 'metabar-travel-alerts.en.json'
Returns ListQrwebRow rows:
  value (object; raw $): {'alerts': [{'titles': [{'alertTitles': 'Travelling with Power Banks', 'id': 'travelling-with-power', 'description': '<p>In line with the Qatar Civil Aviation Authority Regulations and the latest updates issued by the International Civil Aviation Organization (ICAO) and the International Air Transpo
Observed UI action: [{'index': 3, 'kind': 'navigate', 'target': 'https://__bridge_loaded__/', 'mark_ms': 693.2, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 16, 'kind': 'navigate', 'target': 'https://__bridge_loaded__/', 'mark_ms': 19618.74, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 16, 'kind': 'navigate', 'target': 'https://__bridge_loaded__/', 'mark_ms': 19618.74, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]

```python
list_emergency() -> list[ListEmergencyRow]
```
List emergency from GET /qr/content-service/i18n/content/cq:i18n/qr-web/emergency/disruption-agent.i18nListPublish.en.json.
Returns ListEmergencyRow rows:
  locationName (str | None; raw locationName): 'disruption-agent'
  languageNodeList (list | None; raw languageNodeList): [{'languageCode': 'en', 'i18nValueMap': {'reactionImproveQuestion': 'What can we improve? (optional)', 'suggestedQuestion1': 'What are Avios?', 'suggestedQuestion2': 'What are the benefits of joining student club?', 'suggestedQuestion3': 'How do I change my flight booking?', 'suggestedQuestion4': 'H
Observed UI action: [{'index': 2, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/homepage.html', 'mark_ms': 31.42, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 15, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/help.html?iid=ALL75199970', 'mark_ms': 19098.7, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 31, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/baggage/allowance.html', 'mark_ms': 59156.28, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]

```python
detail_offices_details(filter: str, countryCode: str, defaultOfficeId: str) -> list[DetailOfficesDetailsRow]
```
Detail offices details from GET /qr/qrweb/offices-details.json?city={city}&countryCode={countryCode}&defaultOfficeId={defaultOfficeId}.
filter: filter (query city); example 'CHARLOTTESVILLE'
countryCode: query (query countryCode); example 'US'
defaultOfficeId: query (query defaultOfficeId); example ''
Returns DetailOfficesDetailsRow rows:
  id (str | None; raw id): 'en/united-states-of-america/washington-dulles-international-airport'
  label (str | None; raw label): 'Washington Dulles International Airport'
  city (str | None; raw city): 'Washington'
  country (str | None; raw country): 'United States'
  description (str | None; raw addressFirstLine): 'Washington Dulles International Airport, 1 Saarinen Circle'
  description_2 (str | None; raw addressSecondLine): 'Dulles, VA 20166, USA, United States of America'
  description_3 (str | None; raw workingHours): '24 hours a day - 7 days a week'
  latitude (float | None; raw latitude): 38.95305555555556
  longitude (float | None; raw longitude): -77.4563888888889
Observed UI action: [{'index': 19, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeQ-agsAAAAALWU_XOYq4fARXYT63nJOoY-8DXo&co=aHR0cHM6Ly93d3cucWF0YXJhaXJ3YXlzLmNvbTo0NDM.&hl=en&v=bSuJ2xBC8cFy7pM4Z3Hu9boH&size=invisible&anchor-ms=20000&execute-ms=30000&cb=mf0ygy458q9s', 'mark_ms': 20356.55, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}, {'index': 19, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeQ-agsAAAAALWU_XOYq4fARXYT63nJOoY-8DXo&co=aHR0cHM6Ly93d3cucWF0YXJhaXJ3YXlzLmNvbTo0NDM.&hl=en&v=bSuJ2xBC8cFy7pM4Z3Hu9boH&size=invisib

```python
list_fetch_faqs_topfaqs_kbase_qrdigitalfaqs() -> list[ListFetchFaqsTopfaqsKbaseQrdigitalfaqsRow]
```
List fetch faqs topfaqs kbase qrdigitalfaqs from GET /qhelpservices/km/fetchFaqs.topfaqs.kbase_qrdigitalfaqs.json.
Returns ListFetchFaqsTopfaqsKbaseQrdigitalfaqsRow rows:
  id (str | None; raw faqId): '1002739'
  description (str | None; raw vkm:articleBody): '<p><span style="font-family: arial , helvetica , sans-serif;font-size: 10.0pt;color: rgb(0,0,0);" data-mce-style="font-family: arial, helvetica, sans-serif; font-size: 10pt; color: #000000;">a. Offers on fares through qatarairways.com with promo code<br>     i. 10% off Qatar Airways published fares
  id_2 (str | None; raw articleId): 'lTsDxkRRS31nvYEPvqJco5'
  date (float | None; raw articleVersion): 16.0
  vkm_name (str | None; raw vkm:name): 'What benefits can a student avail by enrolling in Student Club?'
Observed UI action: [{'index': 16, 'kind': 'navigate', 'target': 'https://__bridge_loaded__/', 'mark_ms': 19618.74, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]

```python
detail_allowance() -> list[DetailAllowanceRow]
```
Detail allowance from GET /en-us/baggage/allowance.html.
Returns DetailAllowanceRow rows:
  title (str | None; raw title): 'Baggage allowance for flights | Qatar Airways'
  headings (list | None; raw headings): ['Checked and carry-on baggage allowance', 'Checked and carry-on baggage allowance', 'Checked and carry-on baggage allowance', 'Checked and carry-on baggage allowance', 'Baggage allowance per fare type', 'Baggage guidelines', 'Guidelines for dangerous or restricted items', 'Related pages', 'Travelli
  links (list | None; raw links): [{'text': 'here', 'href': 'https://booking.qatarairways.com/nsp/views/retrievePnr.xhtml'}, {'text': 'additional baggage allowance', 'href': 'https://www.qatarairways.com/en/Privilege-Club/membership-tiers.html'}, {'text': 'Do you need to bring more?', 'href': 'https://www.qatarairways.com/en-us/bagg
  tables (list | None; raw tables): [[['', 'Economy Lite', 'Economy Classic', 'Economy Convenience', 'Economy Comfort'], ['Carry-on baggage', '1 piece up to 7kg (15lb)^'], ['Checked baggage (flights to/from Africa or the Americas)', '1 piece up to 23kg (50lb)', '2 pieces up to 23kg (50lb) each'], ['Checked baggage (all other destinati
  text_blocks (list | None; raw text_blocks): ['Checked baggage is included on all Qatar Airways flights. The number and weight of baggage pieces you can carry on your journey with Qatar Airways varies according to the route and cabin class booked.', 'Already booked your trip? You can view your baggage allowance (including membership benefits) 
Observed UI action: [{'index': 31, 'kind': 'navigate', 'target': 'https://www.qatarairways.com/en-us/baggage/allowance.html', 'mark_ms': 59156.28, 'target_id': 'BF5D90F0D583FDDCD2F25FB7AA1C3B1C'}]
