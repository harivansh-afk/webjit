```python
search_usearch(category: str, usearch_id: str, usearch_id_: str, hgTrace: bool, highlight: str, isFirstRequest: bool, isFsr: bool, isPsr: bool, mm: str, page: int, pt: str, usearch_id__: str, searchType: str, usearch_id___: str, sort: str, userLocalTime: str, what: str, where: str) -> list[SearchUsearchRow]
```
Search usearch from GET /api/usearch?category={category}&code={code}&entityCode={entityCode}&hgTrace={hgTrace}&highlight={highlight}&isFirstRequest={isFirstRequest}&isFsr={isFsr}&isPsr={isPsr}&mm={mm}&pageNum={pageNum}&pt={pt}&requestId={requestId}&searchType={searchType}&sessionId={sessionId}&sort.provider={sort.provider}&userLocalTime={userLocalTime}&what={what}&where={where}.
category: query (query category); example 'provider'
usearch_id: id (query code); example 'PS609'
usearch_id_: id (query entityCode); example 'PS609'
hgTrace: other (query hgTrace); example 'false'
highlight: other (query highlight); example 'Optometrist'
isFirstRequest: other (query isFirstRequest); example 'true'
isFsr: other (query isFsr); example 'false'
isPsr: other (query isPsr); example 'false'
mm: other (query mm); example ''
page: page (query pageNum); example '1'
pt: query (query pt); example '39.961960,-83.002983'
usearch_id__: id (query requestId); example 'R5177ec6b4b55c76dae'
searchType: other (query searchType); example 'PracticingSpecialty'
usearch_id___: id (query sessionId); example 'S96e3'
sort: sort (query sort.provider); example 'bestmatch'
userLocalTime: other (query userLocalTime); example '18:06'
what: query (query what); example 'Optometrist'
where: query (query where); example 'Columbus, OH'
Returns SearchUsearchRow rows:
  acceptsNewPatients (bool | None; raw acceptsNewPatients): True
  telehealthAvailable (bool | None; raw telehealthAvailable): False
  isTelehealthOnly (bool | None; raw isTelehealthOnly): False
  sponsorHidePhone (bool | None; raw sponsorHidePhone): False
  sponsorHideAddress (bool | None; raw sponsorHideAddress): False
  hasAffirmingCare (bool | None; raw hasAffirmingCare): False
  address_line1 (str | None; raw address.line1): '81 E Gay St'
  address_line2 (str | None; raw address.line2): 'Columbus, OH 43215'
  addresses (list | None; raw addresses): [{'address1': '81 E Gay St', 'address2': None, 'officeCode': 'XRPT3L', 'officeGuid': '54505258-4c33-0000-0000-000000000000', 'location': {'cityName': 'Columbus', 'neCorner': None, 'swCorner': None, 'midpoint': None, 'cityAndState': 'Columbus, OH', 'encodedCityAndState': 'Columbus%2C+OH', 'cityLink':
  displayLastName (str | None; raw displayLastName): 'Dr. Jordan'
  medChatRefId (None; raw medChatRefId): None
  title (str | None; raw displayName): 'Dr. Christopher Jordan, OD'
  date (None; raw yearsSinceGraduation): None
  hasOasInventoryInTimeframe (bool | None; raw hasOasInventoryInTimeframe): False
  description (list | None; raw specialistDesc): ['Optometrist']
  syndication (None; raw syndication): None
  distance (float | None; raw distance): 0.2
  images (list | None; raw images): [{'type': 'small', 'description': 'small image', 'width': 60, 'height': 80, 'url': '//photos.healthgrades.com/img/silhouettes/silhouette-male_w60h80_v1.jpg'}, {'type': 'medium', 'description': 'medium image', 'width': 90, 'height': 120, 'url': '//photos.healthgrades.com/img/silhouettes/silhouette-ma
  imagePaths (list | None; raw imagePaths): ['//photos.healthgrades.com/img/silhouettes/silhouette-male_w90h120_v1.jpg']
  isOas (bool | None; raw isOas): False
  isOar (bool | None; raw isOar): False
  isHgChoice (None; raw isHgChoice): None
  isPatientFavorite (bool | None; raw isPatientFavorite): False
  isRecommendedProvider (bool | None; raw isRecommendedProvider): True
  enhancedMessage (None; raw enhancedMessage): None
  isPremium (bool | None; raw isPremium): False
  specialty (str | None; raw specialty): 'Optometry'
  id (str | None; raw primaryPracticingSpecialtyCode): 'PS609'
  providerSponsorships (None; raw providerSponsorships): None
  url (str | None; raw providerUrl): '/providers/christopher-jordan-2d6jv'
  gender (str | None; raw gender): 'M'
  strengths (list | None; raw strengths): [{'displayIcon': 'ClockIcon', 'groupIdType': 0, 'isRecentReview': False, 'isTelehealthLink': False, 'linkToSection': None, 'sortOrder': 0, 'telehealthLink': None, 'telehealthVendor': None, 'text': None, 'title': "Appt. wasn't rushed", 'trackingId': None, 'count': 2, 'positiveCount': 2}, {'displayIco
  attributes (list | None; raw attributes): []
  id_2 (str | None; raw pwid): '2D6JV'
  id_3 (str | None; raw npi): '1104848951'
  description_2 (str | None; raw aboutMe): 'Dr. Christopher Jordan, OD, graduated from the Ohio State College of Optometry in 1993, and has practiced full-scope optometric care in Westerville, Ohio for 28 years. Dr. Jordan is a member of the American Optometric Association and serves as Regional Medical Director for the Central Ohio region o
  primaryOfficeName (None; raw primaryOfficeName): None
  age (int | None; raw age): 58
  availability (object | None; raw availability): None
  hasStaticAvailability (bool | None; raw hasStaticAvailability): False
  count (int | None; raw surveyUserCount): 2
  count_2 (int | None; raw surveyCommentCount): None
  roundedYearsOfExperience (None; raw roundedYearsOfExperience): None
  rating (float | None; raw surveyOverallRatingPercent): 100
  rating_2 (float | None; raw surveyOverallRatingScore): 5
  suppressSurveys (bool | None; raw suppressSurveys): False
  rating_3 (int | None; raw surveyStarRatingScore): 10
  sponsor_isPdc (None; raw sponsor.isPdc): None
  sponsor_isEpp (None; raw sponsor.isEpp): None
  sponsor_isAffiliated (bool | None; raw sponsor.isAffiliated): False
  sponsor_featuredHospitalPhoneNumber (None; raw sponsor.featuredHospitalPhoneNumber): None
  url_2 (None; raw sponsor.href): None
  sponsor_logoUrl (None; raw sponsor.logoUrl): None
  sponsor_awardDisplayText (None; raw sponsor.awardDisplayText): None
  sponsor_awardImagePath (None; raw sponsor.awardImagePath): None
  sponsor_name (None; raw sponsor.name): None
  sponsor_phoneNumber (None; raw sponsor.phoneNumber): None
  sponsor_productCode (None; raw sponsor.productCode): None
  id_4 (None; raw sponsor.partnerCode): None
  url_3 (None; raw sponsor.partnerFullAppointmentUrl): None
  description_3 (None; raw sponsor.safeHarborMessage): None
  sponsor_ctaText (None; raw sponsor.ctaText): None
  sponsor_bookingCtaText (str | None; raw sponsor.bookingCtaText): 'Schedule Now'
  id_5 (None; raw displayOffice.guid): None
  id_6 (str | None; raw displayOffice.id): 'XRPT3L'
  displayOffice_rank (str | None; raw displayOffice.rank): '2'
  displayOffice_type (str | None; raw displayOffice.type): 'Office'
  id_7 (str | None; raw displayOffice.cd): 'AD000070659D'
  displayOffice_address (str | None; raw displayOffice.address): '81 E Gay St'
  displayOffice_city (str | None; raw displayOffice.city): 'Columbus'
  displayOffice_state (str | None; raw displayOffice.state): 'OH'
  displayOffice_zip (str | None; raw displayOffice.zip): '43215'
  displayOffice_lat (float | None; raw displayOffice.lat): 39.96371
  displayOffice_lng (float | None; raw displayOffice.lng): -82.99926
  url_4 (None | str; raw displayOffice.url): None
  displayOffice_name (None; raw displayOffice.name): None
  displayOffice_officeName (str | None; raw displayOffice.officeName): 'Dr Mark H Rinkov Inc'
  displayOffice_isPrimaryOffice (bool | None; raw displayOffice.isPrimaryOffice): False
  displayOffice_distanceInMiles (float | None; raw displayOffice.distanceInMiles): 0.23
  displayOffice_phoneNumbers (list | None; raw displayOffice.phoneNumbers): ['(614) 890-3577']
  displayOffice_displayOfficeCityState (str | None; raw displayOffice.displayOfficeCityState): 'Columbus, OH'
  isOasApi (None; raw isOasApi): None
  hasOasAppt (bool | None; raw hasOasAppt): False
  count_3 (int | None; raw payorCount): 0
  payors (None; raw payors): None
  payorCodesNew (list | None; raw payorCodesNew): ['HPY00006D9', 'HPY0000696', 'HPY00005A3', 'HPY0000453', 'HPY00006F7']
  payorNames (list | None; raw payorNames): ['Aetna', 'Anthem Blue Cross Blue Shield', 'Blue Cross Blue Shield', 'Cigna', 'Humana']
  hasNextDayAppointment (bool | None; raw hasNextDayAppointment): None
  id_8 (object | None; raw affiliatedHospitalIDs): None
  hasTopHospital (bool | None; raw hasTopHospital): False
  hasSpecialtyExcellenceHospital (bool | None; raw hasSpecialtyExcellenceHospital): False
  hasTreatmentExcellenceHospital (bool | None; raw hasTreatmentExcellenceHospital): False
  dearDocApiKey (None; raw dearDocApiKey): None
  description_4 (object | None; raw carePhilosophy): None
  zocDocData_physicalLocations (list | None; raw zocDocData.physicalLocations): [{'address1': '636 West Schrock Rd', 'address2': '', 'city': 'Westerville', 'latitude': 40.11165, 'longitude': -82.94777, 'locationName': 'Westerville', 'locationId': 'pr_2cpsLTuUdke4uoapzPqmOS|lo_nR3EUD_MAECy7MTLvJsU8S', 'state': 'OH', 'zipCode': '43081'}]
  zocDocData_virtualLocations (None; raw zocDocData.virtualLocations): None
  zocDocData_nearestPhysicalLocation (None; raw zocDocData.nearestPhysicalLocation): None
  zocDocDataFiltered_physicalLocations (list | None; raw zocDocDataFiltered.physicalLocations): []
  zocDocDataFiltered_virtualLocations (None; raw zocDocDataFiltered.virtualLocations): None
  zocDocDataFiltered_nearestPhysicalLocation (object | None; raw zocDocDataFiltered.nearestPhysicalLocation): {'address1': '636 West Schrock Rd', 'address2': '', 'city': 'Westerville', 'latitude': 40.11165, 'longitude': -82.94777, 'locationName': 'Westerville', 'locationId': 'pr_2cpsLTuUdke4uoapzPqmOS|lo_nR3EUD_MAECy7MTLvJsU8S', 'state': 'OH', 'zipCode': '43081'}
  premiumDisplayOasLabel (str | None; raw premiumDisplayOasLabel): 'call'
  id_9 (str | None; raw zocDocReasonId): 'pc_YWAS2niyPE2v4zui4akrWB'
Observed UI action: [{'index': 34, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'mark_ms': 6716.47, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'index': 34, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'mark_ms': 6716.47, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}]

```python
list_providers() -> list[ListProvidersRow]
```
List providers from GET /providers/1013116581,1104848951,1184605180,1265808125,1407901556,1598311979,1639193675,1639424633,1851314108,1881186302.
Returns ListProvidersRow rows:
  defaultVisitReason_category (str | None; raw defaultVisitReason.category): 'Vision'
  id (str | None; raw defaultVisitReason.id): 'pc_XtIIIaJ2qkmCvfRfrNTCmh'
  title (str | None; raw defaultVisitReason.name): 'Eyeglasses'
  id_2 (str | None; raw defaultVisitReason.specialtyId): 'sp_157'
  defaultVisitReason_specialtyName (str | None; raw defaultVisitReason.specialtyName): 'Optometrist'
  id_3 (str | None; raw npi): '1013116581'
  isValid (bool | None; raw isValid): True
  physicalLocations (list | None; raw physicalLocations): [{'address': {'city': 'Worthington', 'latitude': 40.092186, 'longitude': -83.017624, 'state': 'OH', 'street1': '890 High St', 'street2': 'Ste A', 'zipCode': '43085'}, 'firstAvailabilityDate': '2026-11-05', 'id': 'pr_PrTfaaMgRU2TyMTugbgtJy|lo_C02qVB6dIEKlMZcpQ0Dpdi', 'locationName': 'Clarkson Eyecare
  virtualLocations (list | None; raw virtualLocations): []
  visitReasons (list | None; raw visitReasons): [{'category': 'Vision', 'id': 'pc_VvPZhjU6HkOqFmmtMRICZh', 'name': 'Cataract Consultation', 'specialtyId': 'sp_116', 'specialtyName': 'Ophthalmologist'}, {'category': 'Vision', 'id': 'pc_1Hf7u1J95kGCxAqr69z-Bh', 'name': 'Computer Vision Syndrome', 'specialtyId': 'sp_157', 'specialtyName': 'Optometri
Observed UI action: [{'index': 34, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'mark_ms': 6716.47, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'index': 34, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'mark_ms': 6716.47, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}]

```python
search_usearch_2(filter: str, category: str, filter_: str, filter__: int, usearch_id: str, hgTrace: bool, highlight: str, isFirstRequest: bool, isFsr: bool, isPsr: bool, mm: str, page: int, pt: str, usearch_id_: str, searchType: str, sessionId: str, sort: str, userLocalTime: str, what: str, where: str) -> list[SearchUsearch2Row]
```
Search usearch from GET /api/usearch?availability={availability}&category={category}&code={code}&distances={distances}&entityCode={entityCode}&hgTrace={hgTrace}&highlight={highlight}&isFirstRequest={isFirstRequest}&isFsr={isFsr}&isPsr={isPsr}&mm={mm}&pageNum={pageNum}&pt={pt}&requestId={requestId}&searchType={searchType}&sessionId={sessionId}&sort.provider={sort.provider}&userLocalTime={userLocalTime}&what={what}&where={where}.
filter: filter (query availability); example 'telehealth'
category: query (query category); example 'provider'
filter_: filter (query code); example 'PS609'
filter__: filter (query distances); example '10'
usearch_id: id (query entityCode); example 'PS609'
hgTrace: other (query hgTrace); example 'false'
highlight: query (query highlight); example 'Optometrist'
isFirstRequest: query (query isFirstRequest); example 'false'
isFsr: query (query isFsr); example 'false'
isPsr: other (query isPsr); example 'false'
mm: other (query mm); example ''
page: page (query pageNum); example '1'
pt: query (query pt); example '39.961960,-83.002983'
usearch_id_: id (query requestId); example 'R5177ec6b4b55c76dae'
searchType: query (query searchType); example 'PracticingSpecialty'
sessionId: other (query sessionId); example 'S96e3'
sort: sort (query sort.provider); example 'bestmatch'
userLocalTime: query (query userLocalTime); example '18:06'
what: query (query what); example 'Optometrist'
where: query (query where); example 'Columbus, OH'
Returns SearchUsearch2Row rows:
  acceptsNewPatients (bool | None; raw acceptsNewPatients): True
  telehealthAvailable (bool | None; raw telehealthAvailable): True
  isTelehealthOnly (bool | None; raw isTelehealthOnly): False
  sponsorHidePhone (bool | None; raw sponsorHidePhone): False
  sponsorHideAddress (bool | None; raw sponsorHideAddress): False
  hasAffirmingCare (bool | None; raw hasAffirmingCare): False
  address_line1 (str | None; raw address.line1): '915 Olentangy River Rd Ste 5000'
  address_line2 (str | None; raw address.line2): 'Columbus, OH 43212'
  addresses (list | None; raw addresses): [{'address1': '915 Olentangy River Rd Ste 5000', 'address2': None, 'officeCode': 'X84RCS', 'officeGuid': '52343858-5343-0000-0000-000000000000', 'location': {'cityName': 'Columbus', 'neCorner': None, 'swCorner': None, 'midpoint': None, 'cityAndState': 'Columbus, OH', 'encodedCityAndState': 'Columbus
  displayLastName (str | None; raw displayLastName): 'Dr. Pisano'
  medChatRefId (None; raw medChatRefId): None
  title (str | None; raw displayName): 'Dr. Stephanie Pisano, OD'
  date (None; raw yearsSinceGraduation): None
  hasOasInventoryInTimeframe (bool | None; raw hasOasInventoryInTimeframe): False
  description (list | None; raw specialistDesc): ['Optometrist']
  syndication (None; raw syndication): None
  distance (float | None; raw distance): 1.4
  images (list | None; raw images): [{'type': 'small', 'description': 'small image', 'width': 60, 'height': 80, 'url': '//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w60h80_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg'}, {'type': 'medium', 'description': 'medium image', 'width': 90, 'height': 120, 'url': '//photos.healthgrades.com
  imagePaths (list | None; raw imagePaths): ['//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w90h120_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg']
  isOas (bool | None; raw isOas): False
  isOar (bool | None; raw isOar): False
  isHgChoice (None; raw isHgChoice): None
  isPatientFavorite (bool | None; raw isPatientFavorite): False
  isRecommendedProvider (bool | None; raw isRecommendedProvider): False
  description_2 (None; raw enhancedMessage): None
  isPremium (bool | None; raw isPremium): False
  specialty (str | None; raw specialty): 'Optometry'
  id (str | None; raw primaryPracticingSpecialtyCode): 'PS609'
  providerSponsorships (None; raw providerSponsorships): None
  url (str | None; raw providerUrl): '/providers/stephanie-pisano-xylgstp'
  gender (str | None; raw gender): 'F'
  count (list | None; raw strengths): [{'displayIcon': 'QuoteOpenIcon', 'groupIdType': 0, 'isRecentReview': False, 'isTelehealthLink': False, 'linkToSection': None, 'sortOrder': 0, 'telehealthLink': None, 'telehealthVendor': None, 'text': None, 'title': 'Listened/answered questions', 'trackingId': None, 'count': 1, 'positiveCount': 1}]
  attributes (list | None; raw attributes): [{'displayIcon': 'TelehealthIcon', 'title': 'Offers Telehealth'}]
  id_2 (str | None; raw pwid): 'XYLGSTP'
  id_3 (str | None; raw npi): '1487068953'
  description_3 (str | None; raw aboutMe): 'Fellow of the American Academy of Optometry (FAAO) - estimated only 10% of optometrists hold this accomplishmentFellow of The Scleral Lens Education Soci'
  primaryOfficeName (None; raw primaryOfficeName): None
  age (int | None; raw age): None
  availability (object | None; raw availability): None
  hasStaticAvailability (bool | None; raw hasStaticAvailability): False
  count_2 (int | None; raw surveyUserCount): 2
  count_3 (int | None; raw surveyCommentCount): 2
  roundedYearsOfExperience (None; raw roundedYearsOfExperience): None
  rating (None | float; raw surveyOverallRatingPercent): 60
  rating_2 (None | float; raw surveyOverallRatingScore): 3
  suppressSurveys (bool | None; raw suppressSurveys): False
  rating_3 (int | None; raw surveyStarRatingScore): 6
  sponsor_isPdc (None; raw sponsor.isPdc): None
  sponsor_isEpp (None; raw sponsor.isEpp): None
  sponsor_isAffiliated (bool | None; raw sponsor.isAffiliated): False
  sponsor_featuredHospitalPhoneNumber (None; raw sponsor.featuredHospitalPhoneNumber): None
  url_2 (None; raw sponsor.href): None
  sponsor_logoUrl (None; raw sponsor.logoUrl): None
  description_4 (None; raw sponsor.awardDisplayText): None
  sponsor_awardImagePath (None; raw sponsor.awardImagePath): None
  sponsor_name (None; raw sponsor.name): None
  sponsor_phoneNumber (None; raw sponsor.phoneNumber): None
  id_4 (None; raw sponsor.productCode): None
  id_5 (None; raw sponsor.partnerCode): None
  url_3 (None; raw sponsor.partnerFullAppointmentUrl): None
  description_5 (None; raw sponsor.safeHarborMessage): None
  sponsor_ctaText (None; raw sponsor.ctaText): None
  sponsor_bookingCtaText (str | None; raw sponsor.bookingCtaText): 'Schedule Now'
  id_6 (None; raw displayOffice.guid): None
  id_7 (str | None; raw displayOffice.id): 'X84RCS'
  displayOffice_rank (str | None; raw displayOffice.rank): '1'
  displayOffice_type (str | None; raw displayOffice.type): 'Office'
  id_8 (str | None; raw displayOffice.cd): 'AD0000BD1739'
  displayOffice_address (str | None; raw displayOffice.address): '915 Olentangy River Rd Ste 5000'
  displayOffice_city (str | None; raw displayOffice.city): 'Columbus'
  displayOffice_state (str | None; raw displayOffice.state): 'OH'
  displayOffice_zip (str | None; raw displayOffice.zip): '43212'
  displayOffice_lat (float | None; raw displayOffice.lat): 39.97632
  displayOffice_lng (float | None; raw displayOffice.lng): -83.0227
  url_4 (None | str; raw displayOffice.url): '/group-directory/oh-ohio/columbus/ohio-state-havener-eye-institute-eye-and-ear-institute-x84rcs'
  displayOffice_name (None; raw displayOffice.name): None
  displayOffice_officeName (str | None; raw displayOffice.officeName): 'Ohio State Havener Eye Institute Eye and Ear Institute'
  displayOffice_isPrimaryOffice (bool | None; raw displayOffice.isPrimaryOffice): True
  displayOffice_distanceInMiles (float | None; raw displayOffice.distanceInMiles): 1.44
  displayOffice_phoneNumbers (list | None; raw displayOffice.phoneNumbers): ['(614) 293-8116']
  displayOffice_displayOfficeCityState (str | None; raw displayOffice.displayOfficeCityState): 'Columbus, OH'
  isOasApi (None; raw isOasApi): None
  hasOasAppt (bool | None; raw hasOasAppt): False
  count_4 (int | None; raw payorCount): 0
  payors (None; raw payors): None
  id_9 (list | None; raw payorCodesNew): ['HPY0000619', 'HPY900057B', 'HPY00005A3', 'HPY00006D9', 'HPY000044E', 'HPY0000453', 'HPY0000696', 'HPY0000768', 'HPY0000734']
  payorNames (list | None; raw payorNames): ['Aetna', 'Anthem', 'Anthem Blue Cross Blue Shield', 'Blue Cross Blue Shield', 'Curative', 'First Health', 'Humana', 'Medical Mutual of Ohio', 'UnitedHealthCare']
  hasNextDayAppointment (bool | None; raw hasNextDayAppointment): None
  id_10 (object | None; raw affiliatedHospitalIDs): ['HGSTCCD80596360085']
  hasTopHospital (bool | None; raw hasTopHospital): False
  hasSpecialtyExcellenceHospital (bool | None; raw hasSpecialtyExcellenceHospital): False
  hasTreatmentExcellenceHospital (bool | None; raw hasTreatmentExcellenceHospital): False
  dearDocApiKey (None; raw dearDocApiKey): None
  description_6 (object | None; raw carePhilosophy): None
  premiumDisplayOasLabel (str | None; raw premiumDisplayOasLabel): 'call'
Observed UI action: [{'kind': 'click', 'target': 'SPAN Virtual Visits', 'page_url': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'index': 43, 'mark_ms': 16738.99, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'kind': 'click', 'target': 'SPAN Virtual Visits', 'page_url': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'index': 43, 'mark_ms': 16738.99, 'target_id': '159B70E7D93FCB2

```python
search_what(hl: bool, pt: str, term: str) -> list[SearchWhatRow]
```
Suggest what from GET /api/autosuggest/what?hl={hl}&pt={pt}&term={term}.
hl: query (query hl); example 'true'
pt: query (query pt); example '38.900372,-77.263649'
term: query (query term); example 'O'
Returns SearchWhatRow rows:
  title (str | None; raw title): 'Healthcare Providers Near {Location}'
  category (str | None; raw category): 'Provider'
  catType (str | None; raw catType): 'Provider'
  categoryEnum (int | None; raw categoryEnum): 2
  suggestions (list | None; raw suggestions): [{'content': {'hasContent': True}, 'entity': {'profileUrl': '/physician/dr-ogechi-opara-wd44h?referrerSource=autosuggest', 'providerId': 'WD44H', 'officeCode': 'U4XQ73C', 'cityState': 'Mc Lean, VA', 'imageUrl': '/img/silhouettes/silhouette-female_w60h80_v1.jpg', 'practicingSpecialistDescription': 'F
  searchType (str | None; raw searchType): None
Observed UI action: [{'kind': 'input', 'target': 'INPUT combobox', 'page_url': 'https://www.healthgrades.com/', 'index': 7, 'mark_ms': 3222.49, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'kind': 'input', 'target': 'INPUT combobox', 'page_url': 'https://www.healthgrades.com/', 'index': 8, 'mark_ms': 3284.7, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}]

```python
list_hg_ucms_header() -> list[ListHgUcmsHeaderRow]
```
List hg ucms header from GET /healthguides/ucms-api/hg-ucms-header.
Returns ListHgUcmsHeaderRow rows:
  sideItems (list | None; raw sideItems): [{'link': {'text': 'Find a Doctor By Insurance', 'url': 'https://www.healthgrades.com/insurance-search'}, 'id': 'find-a-doctor-by-insurance', 'title': 'Find a Doctor by Insurance'}, {'link': {'text': 'Help millions of people find the right doctor and care they need', 'url': 'https://www.healthgrades
  subItems (list | None; raw subItems): [{'links': [{'text': 'Family Medicine', 'url': 'https://www.healthgrades.com/family-practice-directory'}, {'text': 'Internal Medicine', 'url': 'https://www.healthgrades.com/internal-medicine-directory'}, {'text': 'Obstetrics & Gynecology', 'url': 'https://www.healthgrades.com/obstetrics-gynecology-d
  id (str | None; raw id): 'find-a-doctor'
  title (str | None; raw title): 'Find a Doctor'
  url (str | None; raw url): 'https://www.healthgrades.com/find-a-doctor'
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/', 'mark_ms': 34.32, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'index': 1, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/', 'mark_ms': 34.32, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}, {'index': 34, 'kind': 'navigate', 'target': 'https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrist&pt=39.961960%2C-83.002983&state=OH&where=Columbus%2C%20OH', 'mark_ms': 6716.47, 'target_id': '159B70E7D93FCB20C465D768E01D2C44'}]
