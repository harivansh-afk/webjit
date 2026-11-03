```python
list_amenities(filter: str, size: int) -> list[ListAmenitiesRow]
```
List amenities from GET /api/search/amenities?fq={fq}&size={size}.
filter: filter (query fq); example 'parent_asset_id:233415'
size: size (query size); example '500'
Returns ListAmenitiesRow rows:
  category (str | None; raw category): 'sports and rec'
  id (str | None; raw entity_id): '23070'
  entity_type (str | None; raw entity_type): 'amenity'
  has_lottery (bool | None; raw has_lottery): False
  id_2 (str | None; raw id): '23070_amenity'
  latitude (str | None; raw latitude): '34.26063000000000'
  longitude (str | None; raw longitude): '-93.22931600000000'
  name (str | None; raw name): 'Playground'
  id_3 (str | None; raw parent_id): '233415'
  parent_name (str | None; raw parent_name): 'ALPINE RIDGE'
  reservable (bool | None; raw reservable): False
  subcategory (str | None; raw subcategory): 'playground'
  type (str | None; raw type): 'Playground'
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
detail_campground(campground_id: int, start_date: str) -> list[DetailCampgroundRow]
```
Detail campground from GET /api/camps/availability/campground/{path_5}/month?start_date={start_date}.
campground_id: id (path path_5); example '233415'
start_date: query (query start_date); example '2026-11-01T00:00:00.000Z'
Returns DetailCampgroundRow rows:
  id (str | None; raw campsites.32004.campsite_id): '32004'
  campsites_32004_site (str | None; raw campsites.32004.site): '23'
  campsites_32004_loop (str | None; raw campsites.32004.loop): 'ALPINE RIDGE '
  campsites_32004_campsite_reserve_type (str | None; raw campsites.32004.campsite_reserve_type): 'Site-Specific'
  date (str | None; raw campsites.32004.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_2 (str | None; raw campsites.32004.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_3 (str | None; raw campsites.32004.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_4 (str | None; raw campsites.32004.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_5 (str | None; raw campsites.32004.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_6 (str | None; raw campsites.32004.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_7 (str | None; raw campsites.32004.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_8 (str | None; raw campsites.32004.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_9 (str | None; raw campsites.32004.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_10 (str | None; raw campsites.32004.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_11 (str | None; raw campsites.32004.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_12 (str | None; raw campsites.32004.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_13 (str | None; raw campsites.32004.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_14 (str | None; raw campsites.32004.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_15 (str | None; raw campsites.32004.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_16 (str | None; raw campsites.32004.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_17 (str | None; raw campsites.32004.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_18 (str | None; raw campsites.32004.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_19 (str | None; raw campsites.32004.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_20 (str | None; raw campsites.32004.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_21 (str | None; raw campsites.32004.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_22 (str | None; raw campsites.32004.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_23 (str | None; raw campsites.32004.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_24 (str | None; raw campsites.32004.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_25 (str | None; raw campsites.32004.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_26 (str | None; raw campsites.32004.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_27 (str | None; raw campsites.32004.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_28 (str | None; raw campsites.32004.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_29 (str | None; raw campsites.32004.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_30 (str | None; raw campsites.32004.availabilities.2026-11-30T00:00:00Z): 'Available'
  count (int | None; raw campsites.32004.quantities.2026-11-01T00:00:00Z): 0
  count_2 (int | None; raw campsites.32004.quantities.2026-11-02T00:00:00Z): 0
  date_31 (int | None; raw campsites.32004.quantities.2026-11-03T00:00:00Z): 1
  count_3 (int | None; raw campsites.32004.quantities.2026-11-04T00:00:00Z): 1
  count_4 (int | None; raw campsites.32004.quantities.2026-11-05T00:00:00Z): 1
  count_5 (int | None; raw campsites.32004.quantities.2026-11-06T00:00:00Z): 1
  date_32 (int | None; raw campsites.32004.quantities.2026-11-07T00:00:00Z): 1
  count_6 (int | None; raw campsites.32004.quantities.2026-11-08T00:00:00Z): 1
  count_7 (int | None; raw campsites.32004.quantities.2026-11-09T00:00:00Z): 1
  count_8 (int | None; raw campsites.32004.quantities.2026-11-10T00:00:00Z): 1
  count_9 (int | None; raw campsites.32004.quantities.2026-11-11T00:00:00Z): 1
  count_10 (int | None; raw campsites.32004.quantities.2026-11-12T00:00:00Z): 1
  count_11 (int | None; raw campsites.32004.quantities.2026-11-13T00:00:00Z): 1
  count_12 (int | None; raw campsites.32004.quantities.2026-11-14T00:00:00Z): 1
  count_13 (int | None; raw campsites.32004.quantities.2026-11-15T00:00:00Z): 1
  count_14 (int | None; raw campsites.32004.quantities.2026-11-16T00:00:00Z): 1
  count_15 (int | None; raw campsites.32004.quantities.2026-11-17T00:00:00Z): 1
  count_16 (int | None; raw campsites.32004.quantities.2026-11-18T00:00:00Z): 0
  count_17 (int | None; raw campsites.32004.quantities.2026-11-19T00:00:00Z): 0
  price (int | None; raw campsites.32004.quantities.2026-11-20T00:00:00Z): 0
  count_18 (int | None; raw campsites.32004.quantities.2026-11-21T00:00:00Z): 0
  count_19 (int | None; raw campsites.32004.quantities.2026-11-22T00:00:00Z): 1
  count_20 (int | None; raw campsites.32004.quantities.2026-11-23T00:00:00Z): 1
  count_21 (int | None; raw campsites.32004.quantities.2026-11-24T00:00:00Z): 1
  count_22 (int | None; raw campsites.32004.quantities.2026-11-25T00:00:00Z): 1
  count_23 (int | None; raw campsites.32004.quantities.2026-11-26T00:00:00Z): 1
  count_24 (int | None; raw campsites.32004.quantities.2026-11-27T00:00:00Z): 0
  count_25 (int | None; raw campsites.32004.quantities.2026-11-28T00:00:00Z): 0
  count_26 (int | None; raw campsites.32004.quantities.2026-11-29T00:00:00Z): 1
  count_27 (int | None; raw campsites.32004.quantities.2026-11-30T00:00:00Z): 1
  campsites_32004_campsite_type (str | None; raw campsites.32004.campsite_type): 'STANDARD ELECTRIC'
  campsites_32004_type_of_use (str | None; raw campsites.32004.type_of_use): 'Overnight'
  campsites_32004_min_num_people (int | None; raw campsites.32004.min_num_people): 1
  campsites_32004_max_num_people (int | None; raw campsites.32004.max_num_people): 8
  rating (str | None; raw campsites.32004.capacity_rating): 'Single'
  campsites_32004_hide_external (bool | None; raw campsites.32004.hide_external): False
  campsites_32004_campsite_rules (None; raw campsites.32004.campsite_rules): None
  campsites_32004_supplemental_camping (None; raw campsites.32004.supplemental_camping): None
  id_2 (str | None; raw campsites.32007.campsite_id): '32007'
  id_3 (str | None; raw campsites.32007.site): '31'
  campsites_32007_loop (str | None; raw campsites.32007.loop): 'ALPINE RIDGE '
  id_4 (str | None; raw campsites.32007.campsite_reserve_type): 'Site-Specific'
  campsites_32007_availabilities_2026_11_01T00_00_00Z (str | None; raw campsites.32007.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_33 (str | None; raw campsites.32007.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_34 (str | None; raw campsites.32007.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_35 (str | None; raw campsites.32007.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_36 (str | None; raw campsites.32007.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_37 (str | None; raw campsites.32007.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_38 (str | None; raw campsites.32007.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_39 (str | None; raw campsites.32007.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_40 (str | None; raw campsites.32007.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_41 (str | None; raw campsites.32007.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_42 (str | None; raw campsites.32007.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_43 (str | None; raw campsites.32007.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_44 (str | None; raw campsites.32007.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_45 (str | None; raw campsites.32007.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_46 (str | None; raw campsites.32007.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_47 (str | None; raw campsites.32007.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_48 (str | None; raw campsites.32007.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_49 (str | None; raw campsites.32007.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_50 (str | None; raw campsites.32007.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_51 (str | None; raw campsites.32007.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_52 (str | None; raw campsites.32007.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_53 (str | None; raw campsites.32007.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_54 (str | None; raw campsites.32007.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_55 (str | None; raw campsites.32007.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  campsites_32007_availabilities_2026_11_25T00_00_00Z (str | None; raw campsites.32007.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_56 (str | None; raw campsites.32007.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_57 (str | None; raw campsites.32007.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_58 (str | None; raw campsites.32007.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_59 (str | None; raw campsites.32007.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_60 (str | None; raw campsites.32007.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_2 (int | None; raw campsites.32007.quantities.2026-11-01T00:00:00Z): 1
  date_61 (int | None; raw campsites.32007.quantities.2026-11-02T00:00:00Z): 1
  count_28 (int | None; raw campsites.32007.quantities.2026-11-03T00:00:00Z): 1
  count_29 (int | None; raw campsites.32007.quantities.2026-11-04T00:00:00Z): 1
  count_30 (int | None; raw campsites.32007.quantities.2026-11-05T00:00:00Z): 1
  count_31 (int | None; raw campsites.32007.quantities.2026-11-06T00:00:00Z): 1
  count_32 (int | None; raw campsites.32007.quantities.2026-11-07T00:00:00Z): 1
  count_33 (int | None; raw campsites.32007.quantities.2026-11-08T00:00:00Z): 1
  count_34 (int | None; raw campsites.32007.quantities.2026-11-09T00:00:00Z): 1
  count_35 (int | None; raw campsites.32007.quantities.2026-11-10T00:00:00Z): 1
  campsites_32007_quantities_2026_11_11T00_00_00Z (int | None; raw campsites.32007.quantities.2026-11-11T00:00:00Z): 1
  count_36 (int | None; raw campsites.32007.quantities.2026-11-12T00:00:00Z): 1
  date_62 (int | None; raw campsites.32007.quantities.2026-11-13T00:00:00Z): 1
  campsites_32007_quantities_2026_11_14T00_00_00Z (int | None; raw campsites.32007.quantities.2026-11-14T00:00:00Z): 1
  price_3 (int | None; raw campsites.32007.quantities.2026-11-15T00:00:00Z): 1
  count_37 (int | None; raw campsites.32007.quantities.2026-11-16T00:00:00Z): 1
  count_38 (int | None; raw campsites.32007.quantities.2026-11-17T00:00:00Z): 1
  count_39 (int | None; raw campsites.32007.quantities.2026-11-18T00:00:00Z): 1
  count_40 (int | None; raw campsites.32007.quantities.2026-11-19T00:00:00Z): 1
  campsites_32007_quantities_2026_11_20T00_00_00Z (int | None; raw campsites.32007.quantities.2026-11-20T00:00:00Z): 0
  count_41 (int | None; raw campsites.32007.quantities.2026-11-21T00:00:00Z): 0
  date_63 (int | None; raw campsites.32007.quantities.2026-11-22T00:00:00Z): 0
  count_42 (int | None; raw campsites.32007.quantities.2026-11-23T00:00:00Z): 0
  date_64 (int | None; raw campsites.32007.quantities.2026-11-24T00:00:00Z): 0
  count_43 (int | None; raw campsites.32007.quantities.2026-11-25T00:00:00Z): 0
  date_65 (int | None; raw campsites.32007.quantities.2026-11-26T00:00:00Z): 0
  count_44 (int | None; raw campsites.32007.quantities.2026-11-27T00:00:00Z): 0
  campsites_32007_quantities_2026_11_28T00_00_00Z (int | None; raw campsites.32007.quantities.2026-11-28T00:00:00Z): 0
  campsites_32007_quantities_2026_11_29T00_00_00Z (int | None; raw campsites.32007.quantities.2026-11-29T00:00:00Z): 1
  price_4 (int | None; raw campsites.32007.quantities.2026-11-30T00:00:00Z): 1
  campsites_32007_campsite_type (str | None; raw campsites.32007.campsite_type): 'STANDARD ELECTRIC'
  campsites_32007_type_of_use (str | None; raw campsites.32007.type_of_use): 'Overnight'
  campsites_32007_min_num_people (int | None; raw campsites.32007.min_num_people): 1
  campsites_32007_max_num_people (int | None; raw campsites.32007.max_num_people): 8
  rating_2 (str | None; raw campsites.32007.capacity_rating): 'Single'
  campsites_32007_hide_external (bool | None; raw campsites.32007.hide_external): False
  campsites_32007_campsite_rules (None; raw campsites.32007.campsite_rules): None
  campsites_32007_supplemental_camping (None; raw campsites.32007.supplemental_camping): None
  id_5 (str | None; raw campsites.32037.campsite_id): '32037'
  campsites_32037_site (str | None; raw campsites.32037.site): '15'
  campsites_32037_loop (str | None; raw campsites.32037.loop): 'ALPINE RIDGE '
  id_6 (str | None; raw campsites.32037.campsite_reserve_type): 'Site-Specific'
  date_66 (str | None; raw campsites.32037.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_67 (str | None; raw campsites.32037.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_68 (str | None; raw campsites.32037.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_69 (str | None; raw campsites.32037.availabilities.2026-11-04T00:00:00Z): 'Closed'
  campsites_32037_availabilities_2026_11_05T00_00_00Z (str | None; raw campsites.32037.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_70 (str | None; raw campsites.32037.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_71 (str | None; raw campsites.32037.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_72 (str | None; raw campsites.32037.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_73 (str | None; raw campsites.32037.availabilities.2026-11-09T00:00:00Z): 'Closed'
  campsites_32037_availabilities_2026_11_10T00_00_00Z (str | None; raw campsites.32037.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_74 (str | None; raw campsites.32037.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_75 (str | None; raw campsites.32037.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_76 (str | None; raw campsites.32037.availabilities.2026-11-13T00:00:00Z): 'Closed'
  campsites_32037_availabilities_2026_11_14T00_00_00Z (str | None; raw campsites.32037.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_77 (str | None; raw campsites.32037.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_78 (str | None; raw campsites.32037.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_79 (str | None; raw campsites.32037.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_80 (str | None; raw campsites.32037.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_81 (str | None; raw campsites.32037.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_82 (str | None; raw campsites.32037.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_83 (str | None; raw campsites.32037.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_84 (str | None; raw campsites.32037.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_85 (str | None; raw campsites.32037.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_86 (str | None; raw campsites.32037.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_87 (str | None; raw campsites.32037.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_88 (str | None; raw campsites.32037.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_89 (str | None; raw campsites.32037.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_90 (str | None; raw campsites.32037.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_91 (str | None; raw campsites.32037.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_92 (str | None; raw campsites.32037.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_5 (int | None; raw campsites.32037.quantities.2026-11-01T00:00:00Z): 1
  date_93 (int | None; raw campsites.32037.quantities.2026-11-02T00:00:00Z): 1
  price_6 (int | None; raw campsites.32037.quantities.2026-11-03T00:00:00Z): 1
  date_94 (int | None; raw campsites.32037.quantities.2026-11-04T00:00:00Z): 1
  campsites_32037_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32037.quantities.2026-11-05T00:00:00Z): 1
  count_45 (int | None; raw campsites.32037.quantities.2026-11-06T00:00:00Z): 1
  price_7 (int | None; raw campsites.32037.quantities.2026-11-07T00:00:00Z): 1
  date_95 (int | None; raw campsites.32037.quantities.2026-11-08T00:00:00Z): 1
  campsites_32037_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32037.quantities.2026-11-09T00:00:00Z): 1
  date_96 (int | None; raw campsites.32037.quantities.2026-11-10T00:00:00Z): 1
  count_46 (int | None; raw campsites.32037.quantities.2026-11-11T00:00:00Z): 1
  price_8 (int | None; raw campsites.32037.quantities.2026-11-12T00:00:00Z): 1
  count_47 (int | None; raw campsites.32037.quantities.2026-11-13T00:00:00Z): 1
  price_9 (int | None; raw campsites.32037.quantities.2026-11-14T00:00:00Z): 1
  campsites_32037_quantities_2026_11_15T00_00_00Z (int | None; raw campsites.32037.quantities.2026-11-15T00:00:00Z): 1
  price_10 (int | None; raw campsites.32037.quantities.2026-11-16T00:00:00Z): 1
  date_97 (int | None; raw campsites.32037.quantities.2026-11-17T00:00:00Z): 1
  date_98 (int | None; raw campsites.32037.quantities.2026-11-18T00:00:00Z): 1
  date_99 (int | None; raw campsites.32037.quantities.2026-11-19T00:00:00Z): 1
  price_11 (int | None; raw campsites.32037.quantities.2026-11-20T00:00:00Z): 1
  price_12 (int | None; raw campsites.32037.quantities.2026-11-21T00:00:00Z): 1
  price_13 (int | None; raw campsites.32037.quantities.2026-11-22T00:00:00Z): 1
  price_14 (int | None; raw campsites.32037.quantities.2026-11-23T00:00:00Z): 1
  campsites_32037_quantities_2026_11_24T00_00_00Z (int | None; raw campsites.32037.quantities.2026-11-24T00:00:00Z): 1
  date_100 (int | None; raw campsites.32037.quantities.2026-11-25T00:00:00Z): 1
  price_15 (int | None; raw campsites.32037.quantities.2026-11-26T00:00:00Z): 1
  date_101 (int | None; raw campsites.32037.quantities.2026-11-27T00:00:00Z): 1
  date_102 (int | None; raw campsites.32037.quantities.2026-11-28T00:00:00Z): 1
  price_16 (int | None; raw campsites.32037.quantities.2026-11-29T00:00:00Z): 1
  price_17 (int | None; raw campsites.32037.quantities.2026-11-30T00:00:00Z): 1
  campsites_32037_campsite_type (str | None; raw campsites.32037.campsite_type): 'STANDARD ELECTRIC'
  campsites_32037_type_of_use (str | None; raw campsites.32037.type_of_use): 'Overnight'
  campsites_32037_min_num_people (int | None; raw campsites.32037.min_num_people): 1
  campsites_32037_max_num_people (int | None; raw campsites.32037.max_num_people): 8
  rating_3 (str | None; raw campsites.32037.capacity_rating): 'Single'
  campsites_32037_hide_external (bool | None; raw campsites.32037.hide_external): False
  campsites_32037_campsite_rules (None; raw campsites.32037.campsite_rules): None
  campsites_32037_supplemental_camping (None; raw campsites.32037.supplemental_camping): None
  id_7 (str | None; raw campsites.32057.campsite_id): '32057'
  campsites_32057_site (str | None; raw campsites.32057.site): '42'
  campsites_32057_loop (str | None; raw campsites.32057.loop): 'ALPINE RIDGE '
  campsites_32057_campsite_reserve_type (str | None; raw campsites.32057.campsite_reserve_type): 'Site-Specific'
  campsites_32057_availabilities_2026_11_01T00_00_00Z (str | None; raw campsites.32057.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_103 (str | None; raw campsites.32057.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_104 (str | None; raw campsites.32057.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_105 (str | None; raw campsites.32057.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_106 (str | None; raw campsites.32057.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_107 (str | None; raw campsites.32057.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_108 (str | None; raw campsites.32057.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_109 (str | None; raw campsites.32057.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_110 (str | None; raw campsites.32057.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_111 (str | None; raw campsites.32057.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_112 (str | None; raw campsites.32057.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_113 (str | None; raw campsites.32057.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_114 (str | None; raw campsites.32057.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_115 (str | None; raw campsites.32057.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_116 (str | None; raw campsites.32057.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_117 (str | None; raw campsites.32057.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_118 (str | None; raw campsites.32057.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_119 (str | None; raw campsites.32057.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_120 (str | None; raw campsites.32057.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_121 (str | None; raw campsites.32057.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_122 (str | None; raw campsites.32057.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_123 (str | None; raw campsites.32057.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_124 (str | None; raw campsites.32057.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_125 (str | None; raw campsites.32057.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_126 (str | None; raw campsites.32057.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_127 (str | None; raw campsites.32057.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_128 (str | None; raw campsites.32057.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_129 (str | None; raw campsites.32057.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_130 (str | None; raw campsites.32057.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_131 (str | None; raw campsites.32057.availabilities.2026-11-30T00:00:00Z): 'Available'
  campsites_32057_quantities_2026_11_01T00_00_00Z (int | None; raw campsites.32057.quantities.2026-11-01T00:00:00Z): 0
  date_132 (int | None; raw campsites.32057.quantities.2026-11-02T00:00:00Z): 0
  count_48 (int | None; raw campsites.32057.quantities.2026-11-03T00:00:00Z): 0
  date_133 (int | None; raw campsites.32057.quantities.2026-11-04T00:00:00Z): 0
  price_18 (int | None; raw campsites.32057.quantities.2026-11-05T00:00:00Z): 0
  date_134 (int | None; raw campsites.32057.quantities.2026-11-06T00:00:00Z): 0
  date_135 (int | None; raw campsites.32057.quantities.2026-11-07T00:00:00Z): 0
  date_136 (int | None; raw campsites.32057.quantities.2026-11-08T00:00:00Z): 1
  date_137 (int | None; raw campsites.32057.quantities.2026-11-09T00:00:00Z): 1
  date_138 (int | None; raw campsites.32057.quantities.2026-11-10T00:00:00Z): 1
  campsites_32057_quantities_2026_11_11T00_00_00Z (int | None; raw campsites.32057.quantities.2026-11-11T00:00:00Z): 1
  date_139 (int | None; raw campsites.32057.quantities.2026-11-12T00:00:00Z): 1
  date_140 (int | None; raw campsites.32057.quantities.2026-11-13T00:00:00Z): 1
  count_49 (int | None; raw campsites.32057.quantities.2026-11-14T00:00:00Z): 1
  date_141 (int | None; raw campsites.32057.quantities.2026-11-15T00:00:00Z): 1
  date_142 (int | None; raw campsites.32057.quantities.2026-11-16T00:00:00Z): 0
  date_143 (int | None; raw campsites.32057.quantities.2026-11-17T00:00:00Z): 0
  date_144 (int | None; raw campsites.32057.quantities.2026-11-18T00:00:00Z): 1
  date_145 (int | None; raw campsites.32057.quantities.2026-11-19T00:00:00Z): 1
  date_146 (int | None; raw campsites.32057.quantities.2026-11-20T00:00:00Z): 1
  price_19 (int | None; raw campsites.32057.quantities.2026-11-21T00:00:00Z): 1
  date_147 (int | None; raw campsites.32057.quantities.2026-11-22T00:00:00Z): 0
  date_148 (int | None; raw campsites.32057.quantities.2026-11-23T00:00:00Z): 0
  date_149 (int | None; raw campsites.32057.quantities.2026-11-24T00:00:00Z): 0
  date_150 (int | None; raw campsites.32057.quantities.2026-11-25T00:00:00Z): 0
  date_151 (int | None; raw campsites.32057.quantities.2026-11-26T00:00:00Z): 0
  date_152 (int | None; raw campsites.32057.quantities.2026-11-27T00:00:00Z): 1
  count_50 (int | None; raw campsites.32057.quantities.2026-11-28T00:00:00Z): 1
  date_153 (int | None; raw campsites.32057.quantities.2026-11-29T00:00:00Z): 1
  date_154 (int | None; raw campsites.32057.quantities.2026-11-30T00:00:00Z): 1
  campsites_32057_campsite_type (str | None; raw campsites.32057.campsite_type): 'STANDARD ELECTRIC'
  campsites_32057_type_of_use (str | None; raw campsites.32057.type_of_use): 'Overnight'
  campsites_32057_min_num_people (int | None; raw campsites.32057.min_num_people): 1
  campsites_32057_max_num_people (int | None; raw campsites.32057.max_num_people): 8
  rating_4 (str | None; raw campsites.32057.capacity_rating): 'Single'
  campsites_32057_hide_external (bool | None; raw campsites.32057.hide_external): False
  campsites_32057_campsite_rules (None; raw campsites.32057.campsite_rules): None
  campsites_32057_supplemental_camping (None; raw campsites.32057.supplemental_camping): None
  id_8 (str | None; raw campsites.32068.campsite_id): '32068'
  campsites_32068_site (str | None; raw campsites.32068.site): '07'
  campsites_32068_loop (str | None; raw campsites.32068.loop): 'ALPINE RIDGE '
  campsites_32068_campsite_reserve_type (str | None; raw campsites.32068.campsite_reserve_type): 'Site-Specific'
  date_155 (str | None; raw campsites.32068.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_156 (str | None; raw campsites.32068.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_157 (str | None; raw campsites.32068.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_158 (str | None; raw campsites.32068.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_159 (str | None; raw campsites.32068.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_160 (str | None; raw campsites.32068.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_161 (str | None; raw campsites.32068.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_162 (str | None; raw campsites.32068.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_163 (str | None; raw campsites.32068.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_164 (str | None; raw campsites.32068.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_165 (str | None; raw campsites.32068.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_166 (str | None; raw campsites.32068.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_167 (str | None; raw campsites.32068.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_168 (str | None; raw campsites.32068.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_169 (str | None; raw campsites.32068.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_170 (str | None; raw campsites.32068.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_171 (str | None; raw campsites.32068.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_172 (str | None; raw campsites.32068.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_173 (str | None; raw campsites.32068.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_174 (str | None; raw campsites.32068.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_175 (str | None; raw campsites.32068.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_176 (str | None; raw campsites.32068.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_177 (str | None; raw campsites.32068.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_178 (str | None; raw campsites.32068.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_179 (str | None; raw campsites.32068.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_180 (str | None; raw campsites.32068.availabilities.2026-11-26T00:00:00Z): 'Closed'
  campsites_32068_availabilities_2026_11_27T00_00_00Z (str | None; raw campsites.32068.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_181 (str | None; raw campsites.32068.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_182 (str | None; raw campsites.32068.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_183 (str | None; raw campsites.32068.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_184 (int | None; raw campsites.32068.quantities.2026-11-01T00:00:00Z): 1
  count_51 (int | None; raw campsites.32068.quantities.2026-11-02T00:00:00Z): 1
  count_52 (int | None; raw campsites.32068.quantities.2026-11-03T00:00:00Z): 1
  count_53 (int | None; raw campsites.32068.quantities.2026-11-04T00:00:00Z): 1
  count_54 (int | None; raw campsites.32068.quantities.2026-11-05T00:00:00Z): 1
  date_185 (int | None; raw campsites.32068.quantities.2026-11-06T00:00:00Z): 1
  price_20 (int | None; raw campsites.32068.quantities.2026-11-07T00:00:00Z): 1
  date_186 (int | None; raw campsites.32068.quantities.2026-11-08T00:00:00Z): 1
  price_21 (int | None; raw campsites.32068.quantities.2026-11-09T00:00:00Z): 1
  count_55 (int | None; raw campsites.32068.quantities.2026-11-10T00:00:00Z): 1
  campsites_32068_quantities_2026_11_11T00_00_00Z (int | None; raw campsites.32068.quantities.2026-11-11T00:00:00Z): 1
  date_187 (int | None; raw campsites.32068.quantities.2026-11-12T00:00:00Z): 1
  date_188 (int | None; raw campsites.32068.quantities.2026-11-13T00:00:00Z): 1
  count_56 (int | None; raw campsites.32068.quantities.2026-11-14T00:00:00Z): 1
  price_22 (int | None; raw campsites.32068.quantities.2026-11-15T00:00:00Z): 1
  count_57 (int | None; raw campsites.32068.quantities.2026-11-16T00:00:00Z): 1
  date_189 (int | None; raw campsites.32068.quantities.2026-11-17T00:00:00Z): 1
  date_190 (int | None; raw campsites.32068.quantities.2026-11-18T00:00:00Z): 1
  count_58 (int | None; raw campsites.32068.quantities.2026-11-19T00:00:00Z): 1
  date_191 (int | None; raw campsites.32068.quantities.2026-11-20T00:00:00Z): 1
  date_192 (int | None; raw campsites.32068.quantities.2026-11-21T00:00:00Z): 1
  date_193 (int | None; raw campsites.32068.quantities.2026-11-22T00:00:00Z): 1
  date_194 (int | None; raw campsites.32068.quantities.2026-11-23T00:00:00Z): 1
  date_195 (int | None; raw campsites.32068.quantities.2026-11-24T00:00:00Z): 1
  price_23 (int | None; raw campsites.32068.quantities.2026-11-25T00:00:00Z): 1
  count_59 (int | None; raw campsites.32068.quantities.2026-11-26T00:00:00Z): 1
  date_196 (int | None; raw campsites.32068.quantities.2026-11-27T00:00:00Z): 1
  date_197 (int | None; raw campsites.32068.quantities.2026-11-28T00:00:00Z): 1
  campsites_32068_quantities_2026_11_29T00_00_00Z (int | None; raw campsites.32068.quantities.2026-11-29T00:00:00Z): 1
  date_198 (int | None; raw campsites.32068.quantities.2026-11-30T00:00:00Z): 1
  campsites_32068_campsite_type (str | None; raw campsites.32068.campsite_type): 'STANDARD ELECTRIC'
  campsites_32068_type_of_use (str | None; raw campsites.32068.type_of_use): 'Overnight'
  campsites_32068_min_num_people (int | None; raw campsites.32068.min_num_people): 1
  campsites_32068_max_num_people (int | None; raw campsites.32068.max_num_people): 8
  rating_5 (str | None; raw campsites.32068.capacity_rating): 'Single'
  campsites_32068_hide_external (bool | None; raw campsites.32068.hide_external): False
  campsites_32068_campsite_rules (None; raw campsites.32068.campsite_rules): None
  campsites_32068_supplemental_camping (None; raw campsites.32068.supplemental_camping): None
  id_9 (str | None; raw campsites.32091.campsite_id): '32091'
  campsites_32091_site (str | None; raw campsites.32091.site): '09'
  campsites_32091_loop (str | None; raw campsites.32091.loop): 'ALPINE RIDGE '
  id_10 (str | None; raw campsites.32091.campsite_reserve_type): 'Site-Specific'
  date_199 (str | None; raw campsites.32091.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_200 (str | None; raw campsites.32091.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_201 (str | None; raw campsites.32091.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_202 (str | None; raw campsites.32091.availabilities.2026-11-04T00:00:00Z): 'Closed'
  campsites_32091_availabilities_2026_11_05T00_00_00Z (str | None; raw campsites.32091.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_203 (str | None; raw campsites.32091.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_204 (str | None; raw campsites.32091.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_205 (str | None; raw campsites.32091.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_206 (str | None; raw campsites.32091.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_207 (str | None; raw campsites.32091.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_208 (str | None; raw campsites.32091.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_209 (str | None; raw campsites.32091.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_210 (str | None; raw campsites.32091.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_211 (str | None; raw campsites.32091.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_212 (str | None; raw campsites.32091.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_213 (str | None; raw campsites.32091.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_214 (str | None; raw campsites.32091.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_215 (str | None; raw campsites.32091.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_216 (str | None; raw campsites.32091.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_217 (str | None; raw campsites.32091.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_218 (str | None; raw campsites.32091.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_219 (str | None; raw campsites.32091.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_220 (str | None; raw campsites.32091.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_221 (str | None; raw campsites.32091.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_222 (str | None; raw campsites.32091.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_223 (str | None; raw campsites.32091.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_224 (str | None; raw campsites.32091.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_225 (str | None; raw campsites.32091.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_226 (str | None; raw campsites.32091.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_227 (str | None; raw campsites.32091.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_228 (int | None; raw campsites.32091.quantities.2026-11-01T00:00:00Z): 1
  date_229 (int | None; raw campsites.32091.quantities.2026-11-02T00:00:00Z): 1
  count_60 (int | None; raw campsites.32091.quantities.2026-11-03T00:00:00Z): 1
  date_230 (int | None; raw campsites.32091.quantities.2026-11-04T00:00:00Z): 1
  date_231 (int | None; raw campsites.32091.quantities.2026-11-05T00:00:00Z): 1
  count_61 (int | None; raw campsites.32091.quantities.2026-11-06T00:00:00Z): 1
  date_232 (int | None; raw campsites.32091.quantities.2026-11-07T00:00:00Z): 1
  date_233 (int | None; raw campsites.32091.quantities.2026-11-08T00:00:00Z): 1
  date_234 (int | None; raw campsites.32091.quantities.2026-11-09T00:00:00Z): 1
  date_235 (int | None; raw campsites.32091.quantities.2026-11-10T00:00:00Z): 1
  date_236 (int | None; raw campsites.32091.quantities.2026-11-11T00:00:00Z): 1
  date_237 (int | None; raw campsites.32091.quantities.2026-11-12T00:00:00Z): 1
  date_238 (int | None; raw campsites.32091.quantities.2026-11-13T00:00:00Z): 1
  date_239 (int | None; raw campsites.32091.quantities.2026-11-14T00:00:00Z): 1
  date_240 (int | None; raw campsites.32091.quantities.2026-11-15T00:00:00Z): 1
  date_241 (int | None; raw campsites.32091.quantities.2026-11-16T00:00:00Z): 1
  date_242 (int | None; raw campsites.32091.quantities.2026-11-17T00:00:00Z): 1
  date_243 (int | None; raw campsites.32091.quantities.2026-11-18T00:00:00Z): 1
  date_244 (int | None; raw campsites.32091.quantities.2026-11-19T00:00:00Z): 1
  date_245 (int | None; raw campsites.32091.quantities.2026-11-20T00:00:00Z): 1
  date_246 (int | None; raw campsites.32091.quantities.2026-11-21T00:00:00Z): 1
  date_247 (int | None; raw campsites.32091.quantities.2026-11-22T00:00:00Z): 1
  date_248 (int | None; raw campsites.32091.quantities.2026-11-23T00:00:00Z): 1
  date_249 (int | None; raw campsites.32091.quantities.2026-11-24T00:00:00Z): 1
  date_250 (int | None; raw campsites.32091.quantities.2026-11-25T00:00:00Z): 1
  date_251 (int | None; raw campsites.32091.quantities.2026-11-26T00:00:00Z): 1
  date_252 (int | None; raw campsites.32091.quantities.2026-11-27T00:00:00Z): 1
  date_253 (int | None; raw campsites.32091.quantities.2026-11-28T00:00:00Z): 1
  date_254 (int | None; raw campsites.32091.quantities.2026-11-29T00:00:00Z): 1
  date_255 (int | None; raw campsites.32091.quantities.2026-11-30T00:00:00Z): 1
  campsites_32091_campsite_type (str | None; raw campsites.32091.campsite_type): 'STANDARD ELECTRIC'
  campsites_32091_type_of_use (str | None; raw campsites.32091.type_of_use): 'Overnight'
  campsites_32091_min_num_people (int | None; raw campsites.32091.min_num_people): 1
  campsites_32091_max_num_people (int | None; raw campsites.32091.max_num_people): 8
  rating_6 (str | None; raw campsites.32091.capacity_rating): 'Single'
  campsites_32091_hide_external (bool | None; raw campsites.32091.hide_external): False
  campsites_32091_campsite_rules (None; raw campsites.32091.campsite_rules): None
  campsites_32091_supplemental_camping (None; raw campsites.32091.supplemental_camping): None
  id_11 (str | None; raw campsites.32093.campsite_id): '32093'
  campsites_32093_site (str | None; raw campsites.32093.site): '49'
  campsites_32093_loop (str | None; raw campsites.32093.loop): 'ALPINE RIDGE '
  id_12 (str | None; raw campsites.32093.campsite_reserve_type): 'Site-Specific'
  date_256 (str | None; raw campsites.32093.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_257 (str | None; raw campsites.32093.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_258 (str | None; raw campsites.32093.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_259 (str | None; raw campsites.32093.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_260 (str | None; raw campsites.32093.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_261 (str | None; raw campsites.32093.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_262 (str | None; raw campsites.32093.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_263 (str | None; raw campsites.32093.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_264 (str | None; raw campsites.32093.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_265 (str | None; raw campsites.32093.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_266 (str | None; raw campsites.32093.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_267 (str | None; raw campsites.32093.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_268 (str | None; raw campsites.32093.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_269 (str | None; raw campsites.32093.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_270 (str | None; raw campsites.32093.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_271 (str | None; raw campsites.32093.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_272 (str | None; raw campsites.32093.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_273 (str | None; raw campsites.32093.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_274 (str | None; raw campsites.32093.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_275 (str | None; raw campsites.32093.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_276 (str | None; raw campsites.32093.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_277 (str | None; raw campsites.32093.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_278 (str | None; raw campsites.32093.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_279 (str | None; raw campsites.32093.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_280 (str | None; raw campsites.32093.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_281 (str | None; raw campsites.32093.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_282 (str | None; raw campsites.32093.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_283 (str | None; raw campsites.32093.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_284 (str | None; raw campsites.32093.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_285 (str | None; raw campsites.32093.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_286 (int | None; raw campsites.32093.quantities.2026-11-01T00:00:00Z): 1
  date_287 (int | None; raw campsites.32093.quantities.2026-11-02T00:00:00Z): 1
  campsites_32093_quantities_2026_11_03T00_00_00Z (int | None; raw campsites.32093.quantities.2026-11-03T00:00:00Z): 1
  price_24 (int | None; raw campsites.32093.quantities.2026-11-04T00:00:00Z): 1
  date_288 (int | None; raw campsites.32093.quantities.2026-11-05T00:00:00Z): 1
  price_25 (int | None; raw campsites.32093.quantities.2026-11-06T00:00:00Z): 1
  date_289 (int | None; raw campsites.32093.quantities.2026-11-07T00:00:00Z): 1
  price_26 (int | None; raw campsites.32093.quantities.2026-11-08T00:00:00Z): 1
  campsites_32093_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32093.quantities.2026-11-09T00:00:00Z): 1
  date_290 (int | None; raw campsites.32093.quantities.2026-11-10T00:00:00Z): 1
  count_62 (int | None; raw campsites.32093.quantities.2026-11-11T00:00:00Z): 1
  date_291 (int | None; raw campsites.32093.quantities.2026-11-12T00:00:00Z): 1
  campsites_32093_quantities_2026_11_13T00_00_00Z (int | None; raw campsites.32093.quantities.2026-11-13T00:00:00Z): 1
  date_292 (int | None; raw campsites.32093.quantities.2026-11-14T00:00:00Z): 1
  price_27 (int | None; raw campsites.32093.quantities.2026-11-15T00:00:00Z): 1
  date_293 (int | None; raw campsites.32093.quantities.2026-11-16T00:00:00Z): 1
  campsites_32093_quantities_2026_11_17T00_00_00Z (int | None; raw campsites.32093.quantities.2026-11-17T00:00:00Z): 1
  price_28 (int | None; raw campsites.32093.quantities.2026-11-18T00:00:00Z): 1
  campsites_32093_quantities_2026_11_19T00_00_00Z (int | None; raw campsites.32093.quantities.2026-11-19T00:00:00Z): 1
  date_294 (int | None; raw campsites.32093.quantities.2026-11-20T00:00:00Z): 1
  date_295 (int | None; raw campsites.32093.quantities.2026-11-21T00:00:00Z): 1
  date_296 (int | None; raw campsites.32093.quantities.2026-11-22T00:00:00Z): 1
  date_297 (int | None; raw campsites.32093.quantities.2026-11-23T00:00:00Z): 1
  date_298 (int | None; raw campsites.32093.quantities.2026-11-24T00:00:00Z): 1
  date_299 (int | None; raw campsites.32093.quantities.2026-11-25T00:00:00Z): 1
  date_300 (int | None; raw campsites.32093.quantities.2026-11-26T00:00:00Z): 1
  date_301 (int | None; raw campsites.32093.quantities.2026-11-27T00:00:00Z): 1
  date_302 (int | None; raw campsites.32093.quantities.2026-11-28T00:00:00Z): 1
  date_303 (int | None; raw campsites.32093.quantities.2026-11-29T00:00:00Z): 1
  date_304 (int | None; raw campsites.32093.quantities.2026-11-30T00:00:00Z): 1
  campsites_32093_campsite_type (str | None; raw campsites.32093.campsite_type): 'STANDARD ELECTRIC'
  campsites_32093_type_of_use (str | None; raw campsites.32093.type_of_use): 'Overnight'
  campsites_32093_min_num_people (int | None; raw campsites.32093.min_num_people): 1
  campsites_32093_max_num_people (int | None; raw campsites.32093.max_num_people): 8
  rating_7 (str | None; raw campsites.32093.capacity_rating): 'Single'
  campsites_32093_hide_external (bool | None; raw campsites.32093.hide_external): False
  campsites_32093_campsite_rules (None; raw campsites.32093.campsite_rules): None
  campsites_32093_supplemental_camping (None; raw campsites.32093.supplemental_camping): None
  id_13 (str | None; raw campsites.32109.campsite_id): '32109'
  id_14 (str | None; raw campsites.32109.site): '08'
  campsites_32109_loop (str | None; raw campsites.32109.loop): 'ALPINE RIDGE '
  campsites_32109_campsite_reserve_type (str | None; raw campsites.32109.campsite_reserve_type): 'Site-Specific'
  date_305 (str | None; raw campsites.32109.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_306 (str | None; raw campsites.32109.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_307 (str | None; raw campsites.32109.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_308 (str | None; raw campsites.32109.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_309 (str | None; raw campsites.32109.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_310 (str | None; raw campsites.32109.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_311 (str | None; raw campsites.32109.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_312 (str | None; raw campsites.32109.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_313 (str | None; raw campsites.32109.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_314 (str | None; raw campsites.32109.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_315 (str | None; raw campsites.32109.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_316 (str | None; raw campsites.32109.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_317 (str | None; raw campsites.32109.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_318 (str | None; raw campsites.32109.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_319 (str | None; raw campsites.32109.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_320 (str | None; raw campsites.32109.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_321 (str | None; raw campsites.32109.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_322 (str | None; raw campsites.32109.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_323 (str | None; raw campsites.32109.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_324 (str | None; raw campsites.32109.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_325 (str | None; raw campsites.32109.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_326 (str | None; raw campsites.32109.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_327 (str | None; raw campsites.32109.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_328 (str | None; raw campsites.32109.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_329 (str | None; raw campsites.32109.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_330 (str | None; raw campsites.32109.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_331 (str | None; raw campsites.32109.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_332 (str | None; raw campsites.32109.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_333 (str | None; raw campsites.32109.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_334 (str | None; raw campsites.32109.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_335 (int | None; raw campsites.32109.quantities.2026-11-01T00:00:00Z): 1
  price_29 (int | None; raw campsites.32109.quantities.2026-11-02T00:00:00Z): 1
  price_30 (int | None; raw campsites.32109.quantities.2026-11-03T00:00:00Z): 1
  date_336 (int | None; raw campsites.32109.quantities.2026-11-04T00:00:00Z): 1
  date_337 (int | None; raw campsites.32109.quantities.2026-11-05T00:00:00Z): 1
  date_338 (int | None; raw campsites.32109.quantities.2026-11-06T00:00:00Z): 1
  price_31 (int | None; raw campsites.32109.quantities.2026-11-07T00:00:00Z): 1
  date_339 (int | None; raw campsites.32109.quantities.2026-11-08T00:00:00Z): 1
  date_340 (int | None; raw campsites.32109.quantities.2026-11-09T00:00:00Z): 1
  date_341 (int | None; raw campsites.32109.quantities.2026-11-10T00:00:00Z): 1
  price_32 (int | None; raw campsites.32109.quantities.2026-11-11T00:00:00Z): 1
  date_342 (int | None; raw campsites.32109.quantities.2026-11-12T00:00:00Z): 1
  date_343 (int | None; raw campsites.32109.quantities.2026-11-13T00:00:00Z): 1
  date_344 (int | None; raw campsites.32109.quantities.2026-11-14T00:00:00Z): 1
  price_33 (int | None; raw campsites.32109.quantities.2026-11-15T00:00:00Z): 1
  date_345 (int | None; raw campsites.32109.quantities.2026-11-16T00:00:00Z): 1
  price_34 (int | None; raw campsites.32109.quantities.2026-11-17T00:00:00Z): 1
  date_346 (int | None; raw campsites.32109.quantities.2026-11-18T00:00:00Z): 1
  date_347 (int | None; raw campsites.32109.quantities.2026-11-19T00:00:00Z): 1
  price_35 (int | None; raw campsites.32109.quantities.2026-11-20T00:00:00Z): 1
  price_36 (int | None; raw campsites.32109.quantities.2026-11-21T00:00:00Z): 1
  date_348 (int | None; raw campsites.32109.quantities.2026-11-22T00:00:00Z): 1
  price_37 (int | None; raw campsites.32109.quantities.2026-11-23T00:00:00Z): 1
  date_349 (int | None; raw campsites.32109.quantities.2026-11-24T00:00:00Z): 1
  price_38 (int | None; raw campsites.32109.quantities.2026-11-25T00:00:00Z): 1
  price_39 (int | None; raw campsites.32109.quantities.2026-11-26T00:00:00Z): 1
  price_40 (int | None; raw campsites.32109.quantities.2026-11-27T00:00:00Z): 1
  price_41 (int | None; raw campsites.32109.quantities.2026-11-28T00:00:00Z): 1
  date_350 (int | None; raw campsites.32109.quantities.2026-11-29T00:00:00Z): 1
  date_351 (int | None; raw campsites.32109.quantities.2026-11-30T00:00:00Z): 1
  campsites_32109_campsite_type (str | None; raw campsites.32109.campsite_type): 'STANDARD ELECTRIC'
  campsites_32109_type_of_use (str | None; raw campsites.32109.type_of_use): 'Overnight'
  campsites_32109_min_num_people (int | None; raw campsites.32109.min_num_people): 1
  campsites_32109_max_num_people (int | None; raw campsites.32109.max_num_people): 8
  rating_8 (str | None; raw campsites.32109.capacity_rating): 'Single'
  campsites_32109_hide_external (bool | None; raw campsites.32109.hide_external): False
  campsites_32109_campsite_rules (None; raw campsites.32109.campsite_rules): None
  campsites_32109_supplemental_camping (None; raw campsites.32109.supplemental_camping): None
  id_15 (str | None; raw campsites.32110.campsite_id): '32110'
  campsites_32110_site (str | None; raw campsites.32110.site): '26'
  campsites_32110_loop (str | None; raw campsites.32110.loop): 'ALPINE RIDGE '
  id_16 (str | None; raw campsites.32110.campsite_reserve_type): 'Site-Specific'
  date_352 (str | None; raw campsites.32110.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_353 (str | None; raw campsites.32110.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_354 (str | None; raw campsites.32110.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_355 (str | None; raw campsites.32110.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_356 (str | None; raw campsites.32110.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_357 (str | None; raw campsites.32110.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_358 (str | None; raw campsites.32110.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_359 (str | None; raw campsites.32110.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_360 (str | None; raw campsites.32110.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_361 (str | None; raw campsites.32110.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_362 (str | None; raw campsites.32110.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_363 (str | None; raw campsites.32110.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_364 (str | None; raw campsites.32110.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_365 (str | None; raw campsites.32110.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_366 (str | None; raw campsites.32110.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_367 (str | None; raw campsites.32110.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_368 (str | None; raw campsites.32110.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_369 (str | None; raw campsites.32110.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_370 (str | None; raw campsites.32110.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_371 (str | None; raw campsites.32110.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_372 (str | None; raw campsites.32110.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_373 (str | None; raw campsites.32110.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_374 (str | None; raw campsites.32110.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_375 (str | None; raw campsites.32110.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_376 (str | None; raw campsites.32110.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_377 (str | None; raw campsites.32110.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_378 (str | None; raw campsites.32110.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_379 (str | None; raw campsites.32110.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_380 (str | None; raw campsites.32110.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_381 (str | None; raw campsites.32110.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_42 (int | None; raw campsites.32110.quantities.2026-11-01T00:00:00Z): 1
  date_382 (int | None; raw campsites.32110.quantities.2026-11-02T00:00:00Z): 1
  price_43 (int | None; raw campsites.32110.quantities.2026-11-03T00:00:00Z): 1
  date_383 (int | None; raw campsites.32110.quantities.2026-11-04T00:00:00Z): 1
  price_44 (int | None; raw campsites.32110.quantities.2026-11-05T00:00:00Z): 1
  price_45 (int | None; raw campsites.32110.quantities.2026-11-06T00:00:00Z): 1
  date_384 (int | None; raw campsites.32110.quantities.2026-11-07T00:00:00Z): 1
  price_46 (int | None; raw campsites.32110.quantities.2026-11-08T00:00:00Z): 1
  date_385 (int | None; raw campsites.32110.quantities.2026-11-09T00:00:00Z): 1
  date_386 (int | None; raw campsites.32110.quantities.2026-11-10T00:00:00Z): 1
  date_387 (int | None; raw campsites.32110.quantities.2026-11-11T00:00:00Z): 1
  price_47 (int | None; raw campsites.32110.quantities.2026-11-12T00:00:00Z): 1
  price_48 (int | None; raw campsites.32110.quantities.2026-11-13T00:00:00Z): 1
  date_388 (int | None; raw campsites.32110.quantities.2026-11-14T00:00:00Z): 1
  date_389 (int | None; raw campsites.32110.quantities.2026-11-15T00:00:00Z): 1
  date_390 (int | None; raw campsites.32110.quantities.2026-11-16T00:00:00Z): 1
  date_391 (int | None; raw campsites.32110.quantities.2026-11-17T00:00:00Z): 1
  price_49 (int | None; raw campsites.32110.quantities.2026-11-18T00:00:00Z): 1
  price_50 (int | None; raw campsites.32110.quantities.2026-11-19T00:00:00Z): 1
  price_51 (int | None; raw campsites.32110.quantities.2026-11-20T00:00:00Z): 1
  date_392 (int | None; raw campsites.32110.quantities.2026-11-21T00:00:00Z): 1
  date_393 (int | None; raw campsites.32110.quantities.2026-11-22T00:00:00Z): 1
  price_52 (int | None; raw campsites.32110.quantities.2026-11-23T00:00:00Z): 1
  date_394 (int | None; raw campsites.32110.quantities.2026-11-24T00:00:00Z): 1
  date_395 (int | None; raw campsites.32110.quantities.2026-11-25T00:00:00Z): 1
  date_396 (int | None; raw campsites.32110.quantities.2026-11-26T00:00:00Z): 1
  price_53 (int | None; raw campsites.32110.quantities.2026-11-27T00:00:00Z): 1
  price_54 (int | None; raw campsites.32110.quantities.2026-11-28T00:00:00Z): 1
  price_55 (int | None; raw campsites.32110.quantities.2026-11-29T00:00:00Z): 1
  price_56 (int | None; raw campsites.32110.quantities.2026-11-30T00:00:00Z): 1
  campsites_32110_campsite_type (str | None; raw campsites.32110.campsite_type): 'STANDARD ELECTRIC'
  campsites_32110_type_of_use (str | None; raw campsites.32110.type_of_use): 'Overnight'
  campsites_32110_min_num_people (int | None; raw campsites.32110.min_num_people): 1
  campsites_32110_max_num_people (int | None; raw campsites.32110.max_num_people): 8
  rating_9 (str | None; raw campsites.32110.capacity_rating): 'Single'
  campsites_32110_hide_external (bool | None; raw campsites.32110.hide_external): False
  description (None; raw campsites.32110.campsite_rules): None
  campsites_32110_supplemental_camping (None; raw campsites.32110.supplemental_camping): None
  id_17 (str | None; raw campsites.32133.campsite_id): '32133'
  id_18 (str | None; raw campsites.32133.site): '02'
  campsites_32133_loop (str | None; raw campsites.32133.loop): 'ALPINE RIDGE '
  campsites_32133_campsite_reserve_type (str | None; raw campsites.32133.campsite_reserve_type): 'Site-Specific'
  date_397 (str | None; raw campsites.32133.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_398 (str | None; raw campsites.32133.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_399 (str | None; raw campsites.32133.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_400 (str | None; raw campsites.32133.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_401 (str | None; raw campsites.32133.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_402 (str | None; raw campsites.32133.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_403 (str | None; raw campsites.32133.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_404 (str | None; raw campsites.32133.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_405 (str | None; raw campsites.32133.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_406 (str | None; raw campsites.32133.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_407 (str | None; raw campsites.32133.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_408 (str | None; raw campsites.32133.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_409 (str | None; raw campsites.32133.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_410 (str | None; raw campsites.32133.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_411 (str | None; raw campsites.32133.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_412 (str | None; raw campsites.32133.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_413 (str | None; raw campsites.32133.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_414 (str | None; raw campsites.32133.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_415 (str | None; raw campsites.32133.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_416 (str | None; raw campsites.32133.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_417 (str | None; raw campsites.32133.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_418 (str | None; raw campsites.32133.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_419 (str | None; raw campsites.32133.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_420 (str | None; raw campsites.32133.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_421 (str | None; raw campsites.32133.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_422 (str | None; raw campsites.32133.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_423 (str | None; raw campsites.32133.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_424 (str | None; raw campsites.32133.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_425 (str | None; raw campsites.32133.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_426 (str | None; raw campsites.32133.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_57 (int | None; raw campsites.32133.quantities.2026-11-01T00:00:00Z): 1
  date_427 (int | None; raw campsites.32133.quantities.2026-11-02T00:00:00Z): 1
  price_58 (int | None; raw campsites.32133.quantities.2026-11-03T00:00:00Z): 1
  price_59 (int | None; raw campsites.32133.quantities.2026-11-04T00:00:00Z): 1
  date_428 (int | None; raw campsites.32133.quantities.2026-11-05T00:00:00Z): 1
  price_60 (int | None; raw campsites.32133.quantities.2026-11-06T00:00:00Z): 1
  date_429 (int | None; raw campsites.32133.quantities.2026-11-07T00:00:00Z): 1
  date_430 (int | None; raw campsites.32133.quantities.2026-11-08T00:00:00Z): 1
  date_431 (int | None; raw campsites.32133.quantities.2026-11-09T00:00:00Z): 1
  campsites_32133_quantities_2026_11_10T00_00_00Z (int | None; raw campsites.32133.quantities.2026-11-10T00:00:00Z): 1
  price_61 (int | None; raw campsites.32133.quantities.2026-11-11T00:00:00Z): 1
  price_62 (int | None; raw campsites.32133.quantities.2026-11-12T00:00:00Z): 1
  price_63 (int | None; raw campsites.32133.quantities.2026-11-13T00:00:00Z): 1
  date_432 (int | None; raw campsites.32133.quantities.2026-11-14T00:00:00Z): 1
  price_64 (int | None; raw campsites.32133.quantities.2026-11-15T00:00:00Z): 1
  date_433 (int | None; raw campsites.32133.quantities.2026-11-16T00:00:00Z): 1
  price_65 (int | None; raw campsites.32133.quantities.2026-11-17T00:00:00Z): 1
  price_66 (int | None; raw campsites.32133.quantities.2026-11-18T00:00:00Z): 1
  price_67 (int | None; raw campsites.32133.quantities.2026-11-19T00:00:00Z): 1
  price_68 (int | None; raw campsites.32133.quantities.2026-11-20T00:00:00Z): 1
  date_434 (int | None; raw campsites.32133.quantities.2026-11-21T00:00:00Z): 1
  price_69 (int | None; raw campsites.32133.quantities.2026-11-22T00:00:00Z): 1
  price_70 (int | None; raw campsites.32133.quantities.2026-11-23T00:00:00Z): 1
  price_71 (int | None; raw campsites.32133.quantities.2026-11-24T00:00:00Z): 1
  price_72 (int | None; raw campsites.32133.quantities.2026-11-25T00:00:00Z): 1
  price_73 (int | None; raw campsites.32133.quantities.2026-11-26T00:00:00Z): 1
  date_435 (int | None; raw campsites.32133.quantities.2026-11-27T00:00:00Z): 1
  price_74 (int | None; raw campsites.32133.quantities.2026-11-28T00:00:00Z): 1
  price_75 (int | None; raw campsites.32133.quantities.2026-11-29T00:00:00Z): 1
  price_76 (int | None; raw campsites.32133.quantities.2026-11-30T00:00:00Z): 1
  campsites_32133_campsite_type (str | None; raw campsites.32133.campsite_type): 'STANDARD ELECTRIC'
  campsites_32133_type_of_use (str | None; raw campsites.32133.type_of_use): 'Overnight'
  campsites_32133_min_num_people (int | None; raw campsites.32133.min_num_people): 1
  campsites_32133_max_num_people (int | None; raw campsites.32133.max_num_people): 8
  rating_10 (str | None; raw campsites.32133.capacity_rating): 'Single'
  campsites_32133_hide_external (bool | None; raw campsites.32133.hide_external): False
  campsites_32133_campsite_rules (None; raw campsites.32133.campsite_rules): None
  campsites_32133_supplemental_camping (None; raw campsites.32133.supplemental_camping): None
  id_19 (str | None; raw campsites.32145.campsite_id): '32145'
  campsites_32145_site (str | None; raw campsites.32145.site): '43'
  campsites_32145_loop (str | None; raw campsites.32145.loop): 'ALPINE RIDGE '
  campsites_32145_campsite_reserve_type (str | None; raw campsites.32145.campsite_reserve_type): 'Site-Specific'
  date_436 (str | None; raw campsites.32145.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_437 (str | None; raw campsites.32145.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_438 (str | None; raw campsites.32145.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_439 (str | None; raw campsites.32145.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_440 (str | None; raw campsites.32145.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_441 (str | None; raw campsites.32145.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_442 (str | None; raw campsites.32145.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_443 (str | None; raw campsites.32145.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_444 (str | None; raw campsites.32145.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_445 (str | None; raw campsites.32145.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_446 (str | None; raw campsites.32145.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_447 (str | None; raw campsites.32145.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_448 (str | None; raw campsites.32145.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_449 (str | None; raw campsites.32145.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_450 (str | None; raw campsites.32145.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_451 (str | None; raw campsites.32145.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_452 (str | None; raw campsites.32145.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_453 (str | None; raw campsites.32145.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_454 (str | None; raw campsites.32145.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_455 (str | None; raw campsites.32145.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_456 (str | None; raw campsites.32145.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_457 (str | None; raw campsites.32145.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_458 (str | None; raw campsites.32145.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_459 (str | None; raw campsites.32145.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_460 (str | None; raw campsites.32145.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_461 (str | None; raw campsites.32145.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_462 (str | None; raw campsites.32145.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_463 (str | None; raw campsites.32145.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_464 (str | None; raw campsites.32145.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_465 (str | None; raw campsites.32145.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_466 (int | None; raw campsites.32145.quantities.2026-11-01T00:00:00Z): 0
  date_467 (int | None; raw campsites.32145.quantities.2026-11-02T00:00:00Z): 0
  date_468 (int | None; raw campsites.32145.quantities.2026-11-03T00:00:00Z): 0
  date_469 (int | None; raw campsites.32145.quantities.2026-11-04T00:00:00Z): 0
  price_77 (int | None; raw campsites.32145.quantities.2026-11-05T00:00:00Z): 0
  date_470 (int | None; raw campsites.32145.quantities.2026-11-06T00:00:00Z): 0
  price_78 (int | None; raw campsites.32145.quantities.2026-11-07T00:00:00Z): 0
  date_471 (int | None; raw campsites.32145.quantities.2026-11-08T00:00:00Z): 0
  price_79 (int | None; raw campsites.32145.quantities.2026-11-09T00:00:00Z): 0
  price_80 (int | None; raw campsites.32145.quantities.2026-11-10T00:00:00Z): 0
  date_472 (int | None; raw campsites.32145.quantities.2026-11-11T00:00:00Z): 0
  price_81 (int | None; raw campsites.32145.quantities.2026-11-12T00:00:00Z): 0
  date_473 (int | None; raw campsites.32145.quantities.2026-11-13T00:00:00Z): 0
  date_474 (int | None; raw campsites.32145.quantities.2026-11-14T00:00:00Z): 0
  price_82 (int | None; raw campsites.32145.quantities.2026-11-15T00:00:00Z): 0
  date_475 (int | None; raw campsites.32145.quantities.2026-11-16T00:00:00Z): 0
  date_476 (int | None; raw campsites.32145.quantities.2026-11-17T00:00:00Z): 0
  price_83 (int | None; raw campsites.32145.quantities.2026-11-18T00:00:00Z): 1
  count_63 (int | None; raw campsites.32145.quantities.2026-11-19T00:00:00Z): 1
  date_477 (int | None; raw campsites.32145.quantities.2026-11-20T00:00:00Z): 1
  price_84 (int | None; raw campsites.32145.quantities.2026-11-21T00:00:00Z): 1
  price_85 (int | None; raw campsites.32145.quantities.2026-11-22T00:00:00Z): 1
  date_478 (int | None; raw campsites.32145.quantities.2026-11-23T00:00:00Z): 0
  price_86 (int | None; raw campsites.32145.quantities.2026-11-24T00:00:00Z): 0
  price_87 (int | None; raw campsites.32145.quantities.2026-11-25T00:00:00Z): 0
  date_479 (int | None; raw campsites.32145.quantities.2026-11-26T00:00:00Z): 0
  date_480 (int | None; raw campsites.32145.quantities.2026-11-27T00:00:00Z): 1
  date_481 (int | None; raw campsites.32145.quantities.2026-11-28T00:00:00Z): 1
  price_88 (int | None; raw campsites.32145.quantities.2026-11-29T00:00:00Z): 1
  price_89 (int | None; raw campsites.32145.quantities.2026-11-30T00:00:00Z): 1
  campsites_32145_campsite_type (str | None; raw campsites.32145.campsite_type): 'STANDARD ELECTRIC'
  campsites_32145_type_of_use (str | None; raw campsites.32145.type_of_use): 'Overnight'
  campsites_32145_min_num_people (int | None; raw campsites.32145.min_num_people): 1
  campsites_32145_max_num_people (int | None; raw campsites.32145.max_num_people): 8
  rating_11 (str | None; raw campsites.32145.capacity_rating): 'Single'
  campsites_32145_hide_external (bool | None; raw campsites.32145.hide_external): False
  description_2 (None; raw campsites.32145.campsite_rules): None
  campsites_32145_supplemental_camping (None; raw campsites.32145.supplemental_camping): None
  id_20 (str | None; raw campsites.32155.campsite_id): '32155'
  campsites_32155_site (str | None; raw campsites.32155.site): '19'
  campsites_32155_loop (str | None; raw campsites.32155.loop): 'ALPINE RIDGE '
  campsites_32155_campsite_reserve_type (str | None; raw campsites.32155.campsite_reserve_type): 'Site-Specific'
  date_482 (str | None; raw campsites.32155.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_483 (str | None; raw campsites.32155.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_484 (str | None; raw campsites.32155.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_485 (str | None; raw campsites.32155.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_486 (str | None; raw campsites.32155.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_487 (str | None; raw campsites.32155.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_488 (str | None; raw campsites.32155.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_489 (str | None; raw campsites.32155.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_490 (str | None; raw campsites.32155.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_491 (str | None; raw campsites.32155.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_492 (str | None; raw campsites.32155.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_493 (str | None; raw campsites.32155.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_494 (str | None; raw campsites.32155.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_495 (str | None; raw campsites.32155.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_496 (str | None; raw campsites.32155.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_497 (str | None; raw campsites.32155.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_498 (str | None; raw campsites.32155.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_499 (str | None; raw campsites.32155.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_500 (str | None; raw campsites.32155.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_501 (str | None; raw campsites.32155.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_502 (str | None; raw campsites.32155.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_503 (str | None; raw campsites.32155.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_504 (str | None; raw campsites.32155.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_505 (str | None; raw campsites.32155.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_506 (str | None; raw campsites.32155.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_507 (str | None; raw campsites.32155.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_508 (str | None; raw campsites.32155.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_509 (str | None; raw campsites.32155.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_510 (str | None; raw campsites.32155.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_511 (str | None; raw campsites.32155.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_512 (int | None; raw campsites.32155.quantities.2026-11-01T00:00:00Z): 1
  date_513 (int | None; raw campsites.32155.quantities.2026-11-02T00:00:00Z): 1
  campsites_32155_quantities_2026_11_03T00_00_00Z (int | None; raw campsites.32155.quantities.2026-11-03T00:00:00Z): 1
  date_514 (int | None; raw campsites.32155.quantities.2026-11-04T00:00:00Z): 1
  date_515 (int | None; raw campsites.32155.quantities.2026-11-05T00:00:00Z): 1
  date_516 (int | None; raw campsites.32155.quantities.2026-11-06T00:00:00Z): 1
  price_90 (int | None; raw campsites.32155.quantities.2026-11-07T00:00:00Z): 1
  price_91 (int | None; raw campsites.32155.quantities.2026-11-08T00:00:00Z): 1
  price_92 (int | None; raw campsites.32155.quantities.2026-11-09T00:00:00Z): 1
  price_93 (int | None; raw campsites.32155.quantities.2026-11-10T00:00:00Z): 1
  date_517 (int | None; raw campsites.32155.quantities.2026-11-11T00:00:00Z): 1
  count_64 (int | None; raw campsites.32155.quantities.2026-11-12T00:00:00Z): 1
  date_518 (int | None; raw campsites.32155.quantities.2026-11-13T00:00:00Z): 1
  date_519 (int | None; raw campsites.32155.quantities.2026-11-14T00:00:00Z): 1
  date_520 (int | None; raw campsites.32155.quantities.2026-11-15T00:00:00Z): 1
  date_521 (int | None; raw campsites.32155.quantities.2026-11-16T00:00:00Z): 1
  date_522 (int | None; raw campsites.32155.quantities.2026-11-17T00:00:00Z): 1
  date_523 (int | None; raw campsites.32155.quantities.2026-11-18T00:00:00Z): 1
  price_94 (int | None; raw campsites.32155.quantities.2026-11-19T00:00:00Z): 1
  count_65 (int | None; raw campsites.32155.quantities.2026-11-20T00:00:00Z): 1
  date_524 (int | None; raw campsites.32155.quantities.2026-11-21T00:00:00Z): 1
  date_525 (int | None; raw campsites.32155.quantities.2026-11-22T00:00:00Z): 1
  date_526 (int | None; raw campsites.32155.quantities.2026-11-23T00:00:00Z): 1
  price_95 (int | None; raw campsites.32155.quantities.2026-11-24T00:00:00Z): 1
  price_96 (int | None; raw campsites.32155.quantities.2026-11-25T00:00:00Z): 1
  price_97 (int | None; raw campsites.32155.quantities.2026-11-26T00:00:00Z): 1
  date_527 (int | None; raw campsites.32155.quantities.2026-11-27T00:00:00Z): 1
  date_528 (int | None; raw campsites.32155.quantities.2026-11-28T00:00:00Z): 1
  price_98 (int | None; raw campsites.32155.quantities.2026-11-29T00:00:00Z): 1
  price_99 (int | None; raw campsites.32155.quantities.2026-11-30T00:00:00Z): 1
  campsites_32155_campsite_type (str | None; raw campsites.32155.campsite_type): 'STANDARD ELECTRIC'
  campsites_32155_type_of_use (str | None; raw campsites.32155.type_of_use): 'Overnight'
  campsites_32155_min_num_people (int | None; raw campsites.32155.min_num_people): 1
  campsites_32155_max_num_people (int | None; raw campsites.32155.max_num_people): 8
  rating_12 (str | None; raw campsites.32155.capacity_rating): 'Single'
  campsites_32155_hide_external (bool | None; raw campsites.32155.hide_external): False
  description_3 (None; raw campsites.32155.campsite_rules): None
  campsites_32155_supplemental_camping (None; raw campsites.32155.supplemental_camping): None
  id_21 (str | None; raw campsites.32174.campsite_id): '32174'
  campsites_32174_site (str | None; raw campsites.32174.site): '24'
  campsites_32174_loop (str | None; raw campsites.32174.loop): 'ALPINE RIDGE '
  id_22 (str | None; raw campsites.32174.campsite_reserve_type): 'Site-Specific'
  date_529 (str | None; raw campsites.32174.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_530 (str | None; raw campsites.32174.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_531 (str | None; raw campsites.32174.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_532 (str | None; raw campsites.32174.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_533 (str | None; raw campsites.32174.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_534 (str | None; raw campsites.32174.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_535 (str | None; raw campsites.32174.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_536 (str | None; raw campsites.32174.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_537 (str | None; raw campsites.32174.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_538 (str | None; raw campsites.32174.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_539 (str | None; raw campsites.32174.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_540 (str | None; raw campsites.32174.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_541 (str | None; raw campsites.32174.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_542 (str | None; raw campsites.32174.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_543 (str | None; raw campsites.32174.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_544 (str | None; raw campsites.32174.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_545 (str | None; raw campsites.32174.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_546 (str | None; raw campsites.32174.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_547 (str | None; raw campsites.32174.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_548 (str | None; raw campsites.32174.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_549 (str | None; raw campsites.32174.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_550 (str | None; raw campsites.32174.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_551 (str | None; raw campsites.32174.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_552 (str | None; raw campsites.32174.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_553 (str | None; raw campsites.32174.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_554 (str | None; raw campsites.32174.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_555 (str | None; raw campsites.32174.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_556 (str | None; raw campsites.32174.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_557 (str | None; raw campsites.32174.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_558 (str | None; raw campsites.32174.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_559 (int | None; raw campsites.32174.quantities.2026-11-01T00:00:00Z): 1
  date_560 (int | None; raw campsites.32174.quantities.2026-11-02T00:00:00Z): 1
  price_100 (int | None; raw campsites.32174.quantities.2026-11-03T00:00:00Z): 1
  date_561 (int | None; raw campsites.32174.quantities.2026-11-04T00:00:00Z): 1
  price_101 (int | None; raw campsites.32174.quantities.2026-11-05T00:00:00Z): 1
  date_562 (int | None; raw campsites.32174.quantities.2026-11-06T00:00:00Z): 1
  date_563 (int | None; raw campsites.32174.quantities.2026-11-07T00:00:00Z): 1
  date_564 (int | None; raw campsites.32174.quantities.2026-11-08T00:00:00Z): 1
  campsites_32174_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32174.quantities.2026-11-09T00:00:00Z): 1
  date_565 (int | None; raw campsites.32174.quantities.2026-11-10T00:00:00Z): 1
  date_566 (int | None; raw campsites.32174.quantities.2026-11-11T00:00:00Z): 1
  date_567 (int | None; raw campsites.32174.quantities.2026-11-12T00:00:00Z): 1
  date_568 (int | None; raw campsites.32174.quantities.2026-11-13T00:00:00Z): 1
  date_569 (int | None; raw campsites.32174.quantities.2026-11-14T00:00:00Z): 1
  price_102 (int | None; raw campsites.32174.quantities.2026-11-15T00:00:00Z): 1
  date_570 (int | None; raw campsites.32174.quantities.2026-11-16T00:00:00Z): 1
  date_571 (int | None; raw campsites.32174.quantities.2026-11-17T00:00:00Z): 1
  date_572 (int | None; raw campsites.32174.quantities.2026-11-18T00:00:00Z): 1
  date_573 (int | None; raw campsites.32174.quantities.2026-11-19T00:00:00Z): 1
  date_574 (int | None; raw campsites.32174.quantities.2026-11-20T00:00:00Z): 1
  date_575 (int | None; raw campsites.32174.quantities.2026-11-21T00:00:00Z): 1
  date_576 (int | None; raw campsites.32174.quantities.2026-11-22T00:00:00Z): 1
  date_577 (int | None; raw campsites.32174.quantities.2026-11-23T00:00:00Z): 1
  date_578 (int | None; raw campsites.32174.quantities.2026-11-24T00:00:00Z): 1
  price_103 (int | None; raw campsites.32174.quantities.2026-11-25T00:00:00Z): 1
  date_579 (int | None; raw campsites.32174.quantities.2026-11-26T00:00:00Z): 1
  date_580 (int | None; raw campsites.32174.quantities.2026-11-27T00:00:00Z): 1
  price_104 (int | None; raw campsites.32174.quantities.2026-11-28T00:00:00Z): 1
  price_105 (int | None; raw campsites.32174.quantities.2026-11-29T00:00:00Z): 1
  price_106 (int | None; raw campsites.32174.quantities.2026-11-30T00:00:00Z): 1
  campsites_32174_campsite_type (str | None; raw campsites.32174.campsite_type): 'STANDARD ELECTRIC'
  campsites_32174_type_of_use (str | None; raw campsites.32174.type_of_use): 'Overnight'
  campsites_32174_min_num_people (int | None; raw campsites.32174.min_num_people): 1
  campsites_32174_max_num_people (int | None; raw campsites.32174.max_num_people): 8
  rating_13 (str | None; raw campsites.32174.capacity_rating): 'Single'
  campsites_32174_hide_external (bool | None; raw campsites.32174.hide_external): False
  campsites_32174_campsite_rules (None; raw campsites.32174.campsite_rules): None
  campsites_32174_supplemental_camping (None; raw campsites.32174.supplemental_camping): None
  id_23 (str | None; raw campsites.32179.campsite_id): '32179'
  campsites_32179_site (str | None; raw campsites.32179.site): '39'
  campsites_32179_loop (str | None; raw campsites.32179.loop): 'ALPINE RIDGE '
  id_24 (str | None; raw campsites.32179.campsite_reserve_type): 'Site-Specific'
  date_581 (str | None; raw campsites.32179.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_582 (str | None; raw campsites.32179.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_583 (str | None; raw campsites.32179.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_584 (str | None; raw campsites.32179.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_585 (str | None; raw campsites.32179.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_586 (str | None; raw campsites.32179.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_587 (str | None; raw campsites.32179.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_588 (str | None; raw campsites.32179.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_589 (str | None; raw campsites.32179.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_590 (str | None; raw campsites.32179.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_591 (str | None; raw campsites.32179.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_592 (str | None; raw campsites.32179.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_593 (str | None; raw campsites.32179.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_594 (str | None; raw campsites.32179.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_595 (str | None; raw campsites.32179.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_596 (str | None; raw campsites.32179.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_597 (str | None; raw campsites.32179.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_598 (str | None; raw campsites.32179.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_599 (str | None; raw campsites.32179.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_600 (str | None; raw campsites.32179.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_601 (str | None; raw campsites.32179.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_602 (str | None; raw campsites.32179.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_603 (str | None; raw campsites.32179.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_604 (str | None; raw campsites.32179.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_605 (str | None; raw campsites.32179.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_606 (str | None; raw campsites.32179.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_607 (str | None; raw campsites.32179.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_608 (str | None; raw campsites.32179.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_609 (str | None; raw campsites.32179.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_610 (str | None; raw campsites.32179.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_107 (int | None; raw campsites.32179.quantities.2026-11-01T00:00:00Z): 1
  date_611 (int | None; raw campsites.32179.quantities.2026-11-02T00:00:00Z): 1
  price_108 (int | None; raw campsites.32179.quantities.2026-11-03T00:00:00Z): 1
  date_612 (int | None; raw campsites.32179.quantities.2026-11-04T00:00:00Z): 1
  price_109 (int | None; raw campsites.32179.quantities.2026-11-05T00:00:00Z): 1
  date_613 (int | None; raw campsites.32179.quantities.2026-11-06T00:00:00Z): 1
  price_110 (int | None; raw campsites.32179.quantities.2026-11-07T00:00:00Z): 1
  date_614 (int | None; raw campsites.32179.quantities.2026-11-08T00:00:00Z): 1
  date_615 (int | None; raw campsites.32179.quantities.2026-11-09T00:00:00Z): 1
  date_616 (int | None; raw campsites.32179.quantities.2026-11-10T00:00:00Z): 1
  price_111 (int | None; raw campsites.32179.quantities.2026-11-11T00:00:00Z): 1
  date_617 (int | None; raw campsites.32179.quantities.2026-11-12T00:00:00Z): 1
  price_112 (int | None; raw campsites.32179.quantities.2026-11-13T00:00:00Z): 1
  date_618 (int | None; raw campsites.32179.quantities.2026-11-14T00:00:00Z): 1
  price_113 (int | None; raw campsites.32179.quantities.2026-11-15T00:00:00Z): 1
  price_114 (int | None; raw campsites.32179.quantities.2026-11-16T00:00:00Z): 1
  date_619 (int | None; raw campsites.32179.quantities.2026-11-17T00:00:00Z): 1
  date_620 (int | None; raw campsites.32179.quantities.2026-11-18T00:00:00Z): 1
  date_621 (int | None; raw campsites.32179.quantities.2026-11-19T00:00:00Z): 1
  price_115 (int | None; raw campsites.32179.quantities.2026-11-20T00:00:00Z): 1
  price_116 (int | None; raw campsites.32179.quantities.2026-11-21T00:00:00Z): 1
  date_622 (int | None; raw campsites.32179.quantities.2026-11-22T00:00:00Z): 1
  date_623 (int | None; raw campsites.32179.quantities.2026-11-23T00:00:00Z): 1
  price_117 (int | None; raw campsites.32179.quantities.2026-11-24T00:00:00Z): 1
  price_118 (int | None; raw campsites.32179.quantities.2026-11-25T00:00:00Z): 1
  date_624 (int | None; raw campsites.32179.quantities.2026-11-26T00:00:00Z): 1
  date_625 (int | None; raw campsites.32179.quantities.2026-11-27T00:00:00Z): 1
  price_119 (int | None; raw campsites.32179.quantities.2026-11-28T00:00:00Z): 1
  price_120 (int | None; raw campsites.32179.quantities.2026-11-29T00:00:00Z): 1
  date_626 (int | None; raw campsites.32179.quantities.2026-11-30T00:00:00Z): 1
  campsites_32179_campsite_type (str | None; raw campsites.32179.campsite_type): 'STANDARD ELECTRIC'
  campsites_32179_type_of_use (str | None; raw campsites.32179.type_of_use): 'Overnight'
  campsites_32179_min_num_people (int | None; raw campsites.32179.min_num_people): 1
  campsites_32179_max_num_people (int | None; raw campsites.32179.max_num_people): 8
  rating_14 (str | None; raw campsites.32179.capacity_rating): 'Single'
  campsites_32179_hide_external (bool | None; raw campsites.32179.hide_external): False
  campsites_32179_campsite_rules (None; raw campsites.32179.campsite_rules): None
  campsites_32179_supplemental_camping (None; raw campsites.32179.supplemental_camping): None
  id_25 (str | None; raw campsites.32189.campsite_id): '32189'
  id_26 (str | None; raw campsites.32189.site): '28'
  campsites_32189_loop (str | None; raw campsites.32189.loop): 'ALPINE RIDGE '
  campsites_32189_campsite_reserve_type (str | None; raw campsites.32189.campsite_reserve_type): 'Site-Specific'
  date_627 (str | None; raw campsites.32189.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_628 (str | None; raw campsites.32189.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_629 (str | None; raw campsites.32189.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_630 (str | None; raw campsites.32189.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_631 (str | None; raw campsites.32189.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_632 (str | None; raw campsites.32189.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_633 (str | None; raw campsites.32189.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_634 (str | None; raw campsites.32189.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_635 (str | None; raw campsites.32189.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_636 (str | None; raw campsites.32189.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_637 (str | None; raw campsites.32189.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_638 (str | None; raw campsites.32189.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_639 (str | None; raw campsites.32189.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_640 (str | None; raw campsites.32189.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_641 (str | None; raw campsites.32189.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_642 (str | None; raw campsites.32189.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_643 (str | None; raw campsites.32189.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_644 (str | None; raw campsites.32189.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_645 (str | None; raw campsites.32189.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_646 (str | None; raw campsites.32189.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_647 (str | None; raw campsites.32189.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_648 (str | None; raw campsites.32189.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_649 (str | None; raw campsites.32189.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_650 (str | None; raw campsites.32189.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_651 (str | None; raw campsites.32189.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_652 (str | None; raw campsites.32189.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_653 (str | None; raw campsites.32189.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_654 (str | None; raw campsites.32189.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_655 (str | None; raw campsites.32189.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_656 (str | None; raw campsites.32189.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_121 (int | None; raw campsites.32189.quantities.2026-11-01T00:00:00Z): 1
  date_657 (int | None; raw campsites.32189.quantities.2026-11-02T00:00:00Z): 1
  campsites_32189_quantities_2026_11_03T00_00_00Z (int | None; raw campsites.32189.quantities.2026-11-03T00:00:00Z): 1
  price_122 (int | None; raw campsites.32189.quantities.2026-11-04T00:00:00Z): 1
  price_123 (int | None; raw campsites.32189.quantities.2026-11-05T00:00:00Z): 1
  count_66 (int | None; raw campsites.32189.quantities.2026-11-06T00:00:00Z): 1
  price_124 (int | None; raw campsites.32189.quantities.2026-11-07T00:00:00Z): 1
  date_658 (int | None; raw campsites.32189.quantities.2026-11-08T00:00:00Z): 1
  date_659 (int | None; raw campsites.32189.quantities.2026-11-09T00:00:00Z): 1
  date_660 (int | None; raw campsites.32189.quantities.2026-11-10T00:00:00Z): 0
  price_125 (int | None; raw campsites.32189.quantities.2026-11-11T00:00:00Z): 1
  price_126 (int | None; raw campsites.32189.quantities.2026-11-12T00:00:00Z): 1
  date_661 (int | None; raw campsites.32189.quantities.2026-11-13T00:00:00Z): 1
  price_127 (int | None; raw campsites.32189.quantities.2026-11-14T00:00:00Z): 1
  date_662 (int | None; raw campsites.32189.quantities.2026-11-15T00:00:00Z): 1
  price_128 (int | None; raw campsites.32189.quantities.2026-11-16T00:00:00Z): 1
  date_663 (int | None; raw campsites.32189.quantities.2026-11-17T00:00:00Z): 1
  date_664 (int | None; raw campsites.32189.quantities.2026-11-18T00:00:00Z): 1
  date_665 (int | None; raw campsites.32189.quantities.2026-11-19T00:00:00Z): 1
  price_129 (int | None; raw campsites.32189.quantities.2026-11-20T00:00:00Z): 1
  price_130 (int | None; raw campsites.32189.quantities.2026-11-21T00:00:00Z): 1
  date_666 (int | None; raw campsites.32189.quantities.2026-11-22T00:00:00Z): 1
  date_667 (int | None; raw campsites.32189.quantities.2026-11-23T00:00:00Z): 1
  price_131 (int | None; raw campsites.32189.quantities.2026-11-24T00:00:00Z): 1
  price_132 (int | None; raw campsites.32189.quantities.2026-11-25T00:00:00Z): 1
  date_668 (int | None; raw campsites.32189.quantities.2026-11-26T00:00:00Z): 1
  price_133 (int | None; raw campsites.32189.quantities.2026-11-27T00:00:00Z): 1
  price_134 (int | None; raw campsites.32189.quantities.2026-11-28T00:00:00Z): 1
  date_669 (int | None; raw campsites.32189.quantities.2026-11-29T00:00:00Z): 1
  price_135 (int | None; raw campsites.32189.quantities.2026-11-30T00:00:00Z): 1
  campsites_32189_campsite_type (str | None; raw campsites.32189.campsite_type): 'STANDARD ELECTRIC'
  campsites_32189_type_of_use (str | None; raw campsites.32189.type_of_use): 'Overnight'
  campsites_32189_min_num_people (int | None; raw campsites.32189.min_num_people): 1
  campsites_32189_max_num_people (int | None; raw campsites.32189.max_num_people): 8
  rating_15 (str | None; raw campsites.32189.capacity_rating): 'Single'
  campsites_32189_hide_external (bool | None; raw campsites.32189.hide_external): False
  campsites_32189_campsite_rules (None; raw campsites.32189.campsite_rules): None
  campsites_32189_supplemental_camping (None; raw campsites.32189.supplemental_camping): None
  id_27 (str | None; raw campsites.32210.campsite_id): '32210'
  campsites_32210_site (str | None; raw campsites.32210.site): '33'
  campsites_32210_loop (str | None; raw campsites.32210.loop): 'ALPINE RIDGE '
  campsites_32210_campsite_reserve_type (str | None; raw campsites.32210.campsite_reserve_type): 'Site-Specific'
  date_670 (str | None; raw campsites.32210.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_671 (str | None; raw campsites.32210.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_672 (str | None; raw campsites.32210.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_673 (str | None; raw campsites.32210.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_674 (str | None; raw campsites.32210.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_675 (str | None; raw campsites.32210.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_676 (str | None; raw campsites.32210.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_677 (str | None; raw campsites.32210.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_678 (str | None; raw campsites.32210.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_679 (str | None; raw campsites.32210.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_680 (str | None; raw campsites.32210.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_681 (str | None; raw campsites.32210.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_682 (str | None; raw campsites.32210.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_683 (str | None; raw campsites.32210.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_684 (str | None; raw campsites.32210.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_685 (str | None; raw campsites.32210.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_686 (str | None; raw campsites.32210.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_687 (str | None; raw campsites.32210.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_688 (str | None; raw campsites.32210.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_689 (str | None; raw campsites.32210.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_690 (str | None; raw campsites.32210.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_691 (str | None; raw campsites.32210.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_692 (str | None; raw campsites.32210.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_693 (str | None; raw campsites.32210.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_694 (str | None; raw campsites.32210.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_695 (str | None; raw campsites.32210.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_696 (str | None; raw campsites.32210.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_697 (str | None; raw campsites.32210.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_698 (str | None; raw campsites.32210.availabilities.2026-11-29T00:00:00Z): 'Reserved'
  date_699 (str | None; raw campsites.32210.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_700 (int | None; raw campsites.32210.quantities.2026-11-01T00:00:00Z): 0
  date_701 (int | None; raw campsites.32210.quantities.2026-11-02T00:00:00Z): 0
  date_702 (int | None; raw campsites.32210.quantities.2026-11-03T00:00:00Z): 0
  date_703 (int | None; raw campsites.32210.quantities.2026-11-04T00:00:00Z): 0
  date_704 (int | None; raw campsites.32210.quantities.2026-11-05T00:00:00Z): 0
  date_705 (int | None; raw campsites.32210.quantities.2026-11-06T00:00:00Z): 0
  date_706 (int | None; raw campsites.32210.quantities.2026-11-07T00:00:00Z): 0
  date_707 (int | None; raw campsites.32210.quantities.2026-11-08T00:00:00Z): 0
  price_136 (int | None; raw campsites.32210.quantities.2026-11-09T00:00:00Z): 1
  date_708 (int | None; raw campsites.32210.quantities.2026-11-10T00:00:00Z): 1
  date_709 (int | None; raw campsites.32210.quantities.2026-11-11T00:00:00Z): 1
  date_710 (int | None; raw campsites.32210.quantities.2026-11-12T00:00:00Z): 1
  date_711 (int | None; raw campsites.32210.quantities.2026-11-13T00:00:00Z): 1
  price_137 (int | None; raw campsites.32210.quantities.2026-11-14T00:00:00Z): 1
  price_138 (int | None; raw campsites.32210.quantities.2026-11-15T00:00:00Z): 0
  date_712 (int | None; raw campsites.32210.quantities.2026-11-16T00:00:00Z): 0
  date_713 (int | None; raw campsites.32210.quantities.2026-11-17T00:00:00Z): 0
  date_714 (int | None; raw campsites.32210.quantities.2026-11-18T00:00:00Z): 0
  date_715 (int | None; raw campsites.32210.quantities.2026-11-19T00:00:00Z): 0
  date_716 (int | None; raw campsites.32210.quantities.2026-11-20T00:00:00Z): 0
  date_717 (int | None; raw campsites.32210.quantities.2026-11-21T00:00:00Z): 0
  price_139 (int | None; raw campsites.32210.quantities.2026-11-22T00:00:00Z): 1
  date_718 (int | None; raw campsites.32210.quantities.2026-11-23T00:00:00Z): 0
  date_719 (int | None; raw campsites.32210.quantities.2026-11-24T00:00:00Z): 0
  date_720 (int | None; raw campsites.32210.quantities.2026-11-25T00:00:00Z): 0
  date_721 (int | None; raw campsites.32210.quantities.2026-11-26T00:00:00Z): 0
  price_140 (int | None; raw campsites.32210.quantities.2026-11-27T00:00:00Z): 0
  date_722 (int | None; raw campsites.32210.quantities.2026-11-28T00:00:00Z): 0
  date_723 (int | None; raw campsites.32210.quantities.2026-11-29T00:00:00Z): 0
  date_724 (int | None; raw campsites.32210.quantities.2026-11-30T00:00:00Z): 1
  campsites_32210_campsite_type (str | None; raw campsites.32210.campsite_type): 'STANDARD ELECTRIC'
  campsites_32210_type_of_use (str | None; raw campsites.32210.type_of_use): 'Overnight'
  campsites_32210_min_num_people (int | None; raw campsites.32210.min_num_people): 1
  campsites_32210_max_num_people (int | None; raw campsites.32210.max_num_people): 8
  rating_16 (str | None; raw campsites.32210.capacity_rating): 'Single'
  campsites_32210_hide_external (bool | None; raw campsites.32210.hide_external): False
  campsites_32210_campsite_rules (None; raw campsites.32210.campsite_rules): None
  campsites_32210_supplemental_camping (None; raw campsites.32210.supplemental_camping): None
  id_28 (str | None; raw campsites.32211.campsite_id): '32211'
  id_29 (str | None; raw campsites.32211.site): '25'
  campsites_32211_loop (str | None; raw campsites.32211.loop): 'ALPINE RIDGE '
  campsites_32211_campsite_reserve_type (str | None; raw campsites.32211.campsite_reserve_type): 'Site-Specific'
  date_725 (str | None; raw campsites.32211.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_726 (str | None; raw campsites.32211.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_727 (str | None; raw campsites.32211.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_728 (str | None; raw campsites.32211.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_729 (str | None; raw campsites.32211.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_730 (str | None; raw campsites.32211.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_731 (str | None; raw campsites.32211.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_732 (str | None; raw campsites.32211.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_733 (str | None; raw campsites.32211.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_734 (str | None; raw campsites.32211.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_735 (str | None; raw campsites.32211.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_736 (str | None; raw campsites.32211.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_737 (str | None; raw campsites.32211.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_738 (str | None; raw campsites.32211.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_739 (str | None; raw campsites.32211.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_740 (str | None; raw campsites.32211.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_741 (str | None; raw campsites.32211.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_742 (str | None; raw campsites.32211.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_743 (str | None; raw campsites.32211.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_744 (str | None; raw campsites.32211.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_745 (str | None; raw campsites.32211.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_746 (str | None; raw campsites.32211.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_747 (str | None; raw campsites.32211.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_748 (str | None; raw campsites.32211.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_749 (str | None; raw campsites.32211.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_750 (str | None; raw campsites.32211.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_751 (str | None; raw campsites.32211.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_752 (str | None; raw campsites.32211.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_753 (str | None; raw campsites.32211.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_754 (str | None; raw campsites.32211.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_755 (int | None; raw campsites.32211.quantities.2026-11-01T00:00:00Z): 1
  date_756 (int | None; raw campsites.32211.quantities.2026-11-02T00:00:00Z): 1
  date_757 (int | None; raw campsites.32211.quantities.2026-11-03T00:00:00Z): 1
  price_141 (int | None; raw campsites.32211.quantities.2026-11-04T00:00:00Z): 1
  price_142 (int | None; raw campsites.32211.quantities.2026-11-05T00:00:00Z): 1
  price_143 (int | None; raw campsites.32211.quantities.2026-11-06T00:00:00Z): 1
  date_758 (int | None; raw campsites.32211.quantities.2026-11-07T00:00:00Z): 1
  price_144 (int | None; raw campsites.32211.quantities.2026-11-08T00:00:00Z): 1
  date_759 (int | None; raw campsites.32211.quantities.2026-11-09T00:00:00Z): 1
  date_760 (int | None; raw campsites.32211.quantities.2026-11-10T00:00:00Z): 1
  price_145 (int | None; raw campsites.32211.quantities.2026-11-11T00:00:00Z): 1
  date_761 (int | None; raw campsites.32211.quantities.2026-11-12T00:00:00Z): 1
  date_762 (int | None; raw campsites.32211.quantities.2026-11-13T00:00:00Z): 1
  date_763 (int | None; raw campsites.32211.quantities.2026-11-14T00:00:00Z): 1
  price_146 (int | None; raw campsites.32211.quantities.2026-11-15T00:00:00Z): 1
  date_764 (int | None; raw campsites.32211.quantities.2026-11-16T00:00:00Z): 1
  date_765 (int | None; raw campsites.32211.quantities.2026-11-17T00:00:00Z): 1
  date_766 (int | None; raw campsites.32211.quantities.2026-11-18T00:00:00Z): 1
  date_767 (int | None; raw campsites.32211.quantities.2026-11-19T00:00:00Z): 1
  date_768 (int | None; raw campsites.32211.quantities.2026-11-20T00:00:00Z): 0
  price_147 (int | None; raw campsites.32211.quantities.2026-11-21T00:00:00Z): 0
  date_769 (int | None; raw campsites.32211.quantities.2026-11-22T00:00:00Z): 0
  date_770 (int | None; raw campsites.32211.quantities.2026-11-23T00:00:00Z): 0
  date_771 (int | None; raw campsites.32211.quantities.2026-11-24T00:00:00Z): 0
  date_772 (int | None; raw campsites.32211.quantities.2026-11-25T00:00:00Z): 0
  date_773 (int | None; raw campsites.32211.quantities.2026-11-26T00:00:00Z): 0
  price_148 (int | None; raw campsites.32211.quantities.2026-11-27T00:00:00Z): 1
  price_149 (int | None; raw campsites.32211.quantities.2026-11-28T00:00:00Z): 1
  date_774 (int | None; raw campsites.32211.quantities.2026-11-29T00:00:00Z): 1
  price_150 (int | None; raw campsites.32211.quantities.2026-11-30T00:00:00Z): 1
  campsites_32211_campsite_type (str | None; raw campsites.32211.campsite_type): 'STANDARD ELECTRIC'
  campsites_32211_type_of_use (str | None; raw campsites.32211.type_of_use): 'Overnight'
  campsites_32211_min_num_people (int | None; raw campsites.32211.min_num_people): 1
  campsites_32211_max_num_people (int | None; raw campsites.32211.max_num_people): 8
  rating_17 (str | None; raw campsites.32211.capacity_rating): 'Single'
  campsites_32211_hide_external (bool | None; raw campsites.32211.hide_external): False
  campsites_32211_campsite_rules (None; raw campsites.32211.campsite_rules): None
  campsites_32211_supplemental_camping (None; raw campsites.32211.supplemental_camping): None
  id_30 (str | None; raw campsites.32258.campsite_id): '32258'
  id_31 (str | None; raw campsites.32258.site): '32'
  campsites_32258_loop (str | None; raw campsites.32258.loop): 'ALPINE RIDGE '
  campsites_32258_campsite_reserve_type (str | None; raw campsites.32258.campsite_reserve_type): 'Site-Specific'
  date_775 (str | None; raw campsites.32258.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_776 (str | None; raw campsites.32258.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_777 (str | None; raw campsites.32258.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_778 (str | None; raw campsites.32258.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_779 (str | None; raw campsites.32258.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_780 (str | None; raw campsites.32258.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_781 (str | None; raw campsites.32258.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_782 (str | None; raw campsites.32258.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_783 (str | None; raw campsites.32258.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_784 (str | None; raw campsites.32258.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_785 (str | None; raw campsites.32258.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_786 (str | None; raw campsites.32258.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_787 (str | None; raw campsites.32258.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_788 (str | None; raw campsites.32258.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_789 (str | None; raw campsites.32258.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_790 (str | None; raw campsites.32258.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_791 (str | None; raw campsites.32258.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_792 (str | None; raw campsites.32258.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_793 (str | None; raw campsites.32258.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_794 (str | None; raw campsites.32258.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_795 (str | None; raw campsites.32258.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_796 (str | None; raw campsites.32258.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_797 (str | None; raw campsites.32258.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_798 (str | None; raw campsites.32258.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_799 (str | None; raw campsites.32258.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_800 (str | None; raw campsites.32258.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_801 (str | None; raw campsites.32258.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_802 (str | None; raw campsites.32258.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_803 (str | None; raw campsites.32258.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_804 (str | None; raw campsites.32258.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_805 (int | None; raw campsites.32258.quantities.2026-11-01T00:00:00Z): 1
  date_806 (int | None; raw campsites.32258.quantities.2026-11-02T00:00:00Z): 1
  date_807 (int | None; raw campsites.32258.quantities.2026-11-03T00:00:00Z): 1
  date_808 (int | None; raw campsites.32258.quantities.2026-11-04T00:00:00Z): 1
  date_809 (int | None; raw campsites.32258.quantities.2026-11-05T00:00:00Z): 1
  price_151 (int | None; raw campsites.32258.quantities.2026-11-06T00:00:00Z): 1
  price_152 (int | None; raw campsites.32258.quantities.2026-11-07T00:00:00Z): 1
  date_810 (int | None; raw campsites.32258.quantities.2026-11-08T00:00:00Z): 1
  price_153 (int | None; raw campsites.32258.quantities.2026-11-09T00:00:00Z): 1
  date_811 (int | None; raw campsites.32258.quantities.2026-11-10T00:00:00Z): 1
  date_812 (int | None; raw campsites.32258.quantities.2026-11-11T00:00:00Z): 1
  date_813 (int | None; raw campsites.32258.quantities.2026-11-12T00:00:00Z): 1
  date_814 (int | None; raw campsites.32258.quantities.2026-11-13T00:00:00Z): 1
  date_815 (int | None; raw campsites.32258.quantities.2026-11-14T00:00:00Z): 1
  price_154 (int | None; raw campsites.32258.quantities.2026-11-15T00:00:00Z): 1
  date_816 (int | None; raw campsites.32258.quantities.2026-11-16T00:00:00Z): 1
  price_155 (int | None; raw campsites.32258.quantities.2026-11-17T00:00:00Z): 1
  date_817 (int | None; raw campsites.32258.quantities.2026-11-18T00:00:00Z): 1
  date_818 (int | None; raw campsites.32258.quantities.2026-11-19T00:00:00Z): 1
  date_819 (int | None; raw campsites.32258.quantities.2026-11-20T00:00:00Z): 1
  price_156 (int | None; raw campsites.32258.quantities.2026-11-21T00:00:00Z): 1
  date_820 (int | None; raw campsites.32258.quantities.2026-11-22T00:00:00Z): 1
  date_821 (int | None; raw campsites.32258.quantities.2026-11-23T00:00:00Z): 1
  price_157 (int | None; raw campsites.32258.quantities.2026-11-24T00:00:00Z): 1
  date_822 (int | None; raw campsites.32258.quantities.2026-11-25T00:00:00Z): 1
  date_823 (int | None; raw campsites.32258.quantities.2026-11-26T00:00:00Z): 1
  price_158 (int | None; raw campsites.32258.quantities.2026-11-27T00:00:00Z): 1
  date_824 (int | None; raw campsites.32258.quantities.2026-11-28T00:00:00Z): 1
  date_825 (int | None; raw campsites.32258.quantities.2026-11-29T00:00:00Z): 1
  price_159 (int | None; raw campsites.32258.quantities.2026-11-30T00:00:00Z): 1
  campsites_32258_campsite_type (str | None; raw campsites.32258.campsite_type): 'STANDARD ELECTRIC'
  campsites_32258_type_of_use (str | None; raw campsites.32258.type_of_use): 'Overnight'
  campsites_32258_min_num_people (int | None; raw campsites.32258.min_num_people): 1
  campsites_32258_max_num_people (int | None; raw campsites.32258.max_num_people): 8
  rating_18 (str | None; raw campsites.32258.capacity_rating): 'Single'
  campsites_32258_hide_external (bool | None; raw campsites.32258.hide_external): False
  campsites_32258_campsite_rules (None; raw campsites.32258.campsite_rules): None
  campsites_32258_supplemental_camping (None; raw campsites.32258.supplemental_camping): None
  id_32 (str | None; raw campsites.32307.campsite_id): '32307'
  campsites_32307_site (str | None; raw campsites.32307.site): '14'
  campsites_32307_loop (str | None; raw campsites.32307.loop): 'ALPINE RIDGE '
  campsites_32307_campsite_reserve_type (str | None; raw campsites.32307.campsite_reserve_type): 'Site-Specific'
  date_826 (str | None; raw campsites.32307.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_827 (str | None; raw campsites.32307.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_828 (str | None; raw campsites.32307.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_829 (str | None; raw campsites.32307.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_830 (str | None; raw campsites.32307.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_831 (str | None; raw campsites.32307.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_832 (str | None; raw campsites.32307.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_833 (str | None; raw campsites.32307.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_834 (str | None; raw campsites.32307.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_835 (str | None; raw campsites.32307.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_836 (str | None; raw campsites.32307.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_837 (str | None; raw campsites.32307.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_838 (str | None; raw campsites.32307.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_839 (str | None; raw campsites.32307.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_840 (str | None; raw campsites.32307.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_841 (str | None; raw campsites.32307.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_842 (str | None; raw campsites.32307.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_843 (str | None; raw campsites.32307.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_844 (str | None; raw campsites.32307.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_845 (str | None; raw campsites.32307.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_846 (str | None; raw campsites.32307.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_847 (str | None; raw campsites.32307.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_848 (str | None; raw campsites.32307.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_849 (str | None; raw campsites.32307.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_850 (str | None; raw campsites.32307.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_851 (str | None; raw campsites.32307.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_852 (str | None; raw campsites.32307.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_853 (str | None; raw campsites.32307.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_854 (str | None; raw campsites.32307.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_855 (str | None; raw campsites.32307.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_856 (int | None; raw campsites.32307.quantities.2026-11-01T00:00:00Z): 1
  price_160 (int | None; raw campsites.32307.quantities.2026-11-02T00:00:00Z): 1
  price_161 (int | None; raw campsites.32307.quantities.2026-11-03T00:00:00Z): 1
  price_162 (int | None; raw campsites.32307.quantities.2026-11-04T00:00:00Z): 1
  price_163 (int | None; raw campsites.32307.quantities.2026-11-05T00:00:00Z): 1
  date_857 (int | None; raw campsites.32307.quantities.2026-11-06T00:00:00Z): 1
  date_858 (int | None; raw campsites.32307.quantities.2026-11-07T00:00:00Z): 1
  date_859 (int | None; raw campsites.32307.quantities.2026-11-08T00:00:00Z): 1
  date_860 (int | None; raw campsites.32307.quantities.2026-11-09T00:00:00Z): 1
  price_164 (int | None; raw campsites.32307.quantities.2026-11-10T00:00:00Z): 1
  date_861 (int | None; raw campsites.32307.quantities.2026-11-11T00:00:00Z): 1
  price_165 (int | None; raw campsites.32307.quantities.2026-11-12T00:00:00Z): 1
  date_862 (int | None; raw campsites.32307.quantities.2026-11-13T00:00:00Z): 1
  date_863 (int | None; raw campsites.32307.quantities.2026-11-14T00:00:00Z): 1
  date_864 (int | None; raw campsites.32307.quantities.2026-11-15T00:00:00Z): 1
  date_865 (int | None; raw campsites.32307.quantities.2026-11-16T00:00:00Z): 1
  price_166 (int | None; raw campsites.32307.quantities.2026-11-17T00:00:00Z): 1
  price_167 (int | None; raw campsites.32307.quantities.2026-11-18T00:00:00Z): 1
  date_866 (int | None; raw campsites.32307.quantities.2026-11-19T00:00:00Z): 1
  price_168 (int | None; raw campsites.32307.quantities.2026-11-20T00:00:00Z): 1
  price_169 (int | None; raw campsites.32307.quantities.2026-11-21T00:00:00Z): 1
  price_170 (int | None; raw campsites.32307.quantities.2026-11-22T00:00:00Z): 1
  date_867 (int | None; raw campsites.32307.quantities.2026-11-23T00:00:00Z): 1
  price_171 (int | None; raw campsites.32307.quantities.2026-11-24T00:00:00Z): 1
  date_868 (int | None; raw campsites.32307.quantities.2026-11-25T00:00:00Z): 1
  date_869 (int | None; raw campsites.32307.quantities.2026-11-26T00:00:00Z): 1
  price_172 (int | None; raw campsites.32307.quantities.2026-11-27T00:00:00Z): 1
  date_870 (int | None; raw campsites.32307.quantities.2026-11-28T00:00:00Z): 1
  price_173 (int | None; raw campsites.32307.quantities.2026-11-29T00:00:00Z): 1
  date_871 (int | None; raw campsites.32307.quantities.2026-11-30T00:00:00Z): 1
  campsites_32307_campsite_type (str | None; raw campsites.32307.campsite_type): 'STANDARD ELECTRIC'
  campsites_32307_type_of_use (str | None; raw campsites.32307.type_of_use): 'Overnight'
  campsites_32307_min_num_people (int | None; raw campsites.32307.min_num_people): 1
  campsites_32307_max_num_people (int | None; raw campsites.32307.max_num_people): 8
  rating_19 (str | None; raw campsites.32307.capacity_rating): 'Single'
  campsites_32307_hide_external (bool | None; raw campsites.32307.hide_external): False
  description_4 (None; raw campsites.32307.campsite_rules): None
  campsites_32307_supplemental_camping (None; raw campsites.32307.supplemental_camping): None
  id_33 (str | None; raw campsites.32345.campsite_id): '32345'
  campsites_32345_site (str | None; raw campsites.32345.site): '47'
  campsites_32345_loop (str | None; raw campsites.32345.loop): 'ALPINE RIDGE '
  campsites_32345_campsite_reserve_type (str | None; raw campsites.32345.campsite_reserve_type): 'Site-Specific'
  date_872 (str | None; raw campsites.32345.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_873 (str | None; raw campsites.32345.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_874 (str | None; raw campsites.32345.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_875 (str | None; raw campsites.32345.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_876 (str | None; raw campsites.32345.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_877 (str | None; raw campsites.32345.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_878 (str | None; raw campsites.32345.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_879 (str | None; raw campsites.32345.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_880 (str | None; raw campsites.32345.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_881 (str | None; raw campsites.32345.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_882 (str | None; raw campsites.32345.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_883 (str | None; raw campsites.32345.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_884 (str | None; raw campsites.32345.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_885 (str | None; raw campsites.32345.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_886 (str | None; raw campsites.32345.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_887 (str | None; raw campsites.32345.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_888 (str | None; raw campsites.32345.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_889 (str | None; raw campsites.32345.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_890 (str | None; raw campsites.32345.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_891 (str | None; raw campsites.32345.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_892 (str | None; raw campsites.32345.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_893 (str | None; raw campsites.32345.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_894 (str | None; raw campsites.32345.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_895 (str | None; raw campsites.32345.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_896 (str | None; raw campsites.32345.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_897 (str | None; raw campsites.32345.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_898 (str | None; raw campsites.32345.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_899 (str | None; raw campsites.32345.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_900 (str | None; raw campsites.32345.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_901 (str | None; raw campsites.32345.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_902 (int | None; raw campsites.32345.quantities.2026-11-01T00:00:00Z): 1
  count_67 (int | None; raw campsites.32345.quantities.2026-11-02T00:00:00Z): 1
  price_174 (int | None; raw campsites.32345.quantities.2026-11-03T00:00:00Z): 1
  price_175 (int | None; raw campsites.32345.quantities.2026-11-04T00:00:00Z): 1
  price_176 (int | None; raw campsites.32345.quantities.2026-11-05T00:00:00Z): 1
  price_177 (int | None; raw campsites.32345.quantities.2026-11-06T00:00:00Z): 1
  date_903 (int | None; raw campsites.32345.quantities.2026-11-07T00:00:00Z): 1
  count_68 (int | None; raw campsites.32345.quantities.2026-11-08T00:00:00Z): 1
  price_178 (int | None; raw campsites.32345.quantities.2026-11-09T00:00:00Z): 1
  date_904 (int | None; raw campsites.32345.quantities.2026-11-10T00:00:00Z): 1
  price_179 (int | None; raw campsites.32345.quantities.2026-11-11T00:00:00Z): 1
  price_180 (int | None; raw campsites.32345.quantities.2026-11-12T00:00:00Z): 1
  price_181 (int | None; raw campsites.32345.quantities.2026-11-13T00:00:00Z): 1
  price_182 (int | None; raw campsites.32345.quantities.2026-11-14T00:00:00Z): 1
  price_183 (int | None; raw campsites.32345.quantities.2026-11-15T00:00:00Z): 1
  price_184 (int | None; raw campsites.32345.quantities.2026-11-16T00:00:00Z): 1
  date_905 (int | None; raw campsites.32345.quantities.2026-11-17T00:00:00Z): 1
  date_906 (int | None; raw campsites.32345.quantities.2026-11-18T00:00:00Z): 1
  price_185 (int | None; raw campsites.32345.quantities.2026-11-19T00:00:00Z): 1
  date_907 (int | None; raw campsites.32345.quantities.2026-11-20T00:00:00Z): 1
  date_908 (int | None; raw campsites.32345.quantities.2026-11-21T00:00:00Z): 1
  date_909 (int | None; raw campsites.32345.quantities.2026-11-22T00:00:00Z): 1
  price_186 (int | None; raw campsites.32345.quantities.2026-11-23T00:00:00Z): 1
  price_187 (int | None; raw campsites.32345.quantities.2026-11-24T00:00:00Z): 1
  price_188 (int | None; raw campsites.32345.quantities.2026-11-25T00:00:00Z): 1
  date_910 (int | None; raw campsites.32345.quantities.2026-11-26T00:00:00Z): 1
  date_911 (int | None; raw campsites.32345.quantities.2026-11-27T00:00:00Z): 1
  price_189 (int | None; raw campsites.32345.quantities.2026-11-28T00:00:00Z): 1
  date_912 (int | None; raw campsites.32345.quantities.2026-11-29T00:00:00Z): 1
  date_913 (int | None; raw campsites.32345.quantities.2026-11-30T00:00:00Z): 1
  campsites_32345_campsite_type (str | None; raw campsites.32345.campsite_type): 'STANDARD ELECTRIC'
  campsites_32345_type_of_use (str | None; raw campsites.32345.type_of_use): 'Overnight'
  campsites_32345_min_num_people (int | None; raw campsites.32345.min_num_people): 1
  campsites_32345_max_num_people (int | None; raw campsites.32345.max_num_people): 8
  rating_20 (str | None; raw campsites.32345.capacity_rating): 'Single'
  campsites_32345_hide_external (bool | None; raw campsites.32345.hide_external): False
  description_5 (None; raw campsites.32345.campsite_rules): None
  campsites_32345_supplemental_camping (None; raw campsites.32345.supplemental_camping): None
  id_34 (str | None; raw campsites.32348.campsite_id): '32348'
  campsites_32348_site (str | None; raw campsites.32348.site): '46'
  campsites_32348_loop (str | None; raw campsites.32348.loop): 'ALPINE RIDGE '
  campsites_32348_campsite_reserve_type (str | None; raw campsites.32348.campsite_reserve_type): 'Site-Specific'
  date_914 (str | None; raw campsites.32348.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_915 (str | None; raw campsites.32348.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_916 (str | None; raw campsites.32348.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_917 (str | None; raw campsites.32348.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_918 (str | None; raw campsites.32348.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_919 (str | None; raw campsites.32348.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_920 (str | None; raw campsites.32348.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_921 (str | None; raw campsites.32348.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_922 (str | None; raw campsites.32348.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_923 (str | None; raw campsites.32348.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_924 (str | None; raw campsites.32348.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_925 (str | None; raw campsites.32348.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_926 (str | None; raw campsites.32348.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_927 (str | None; raw campsites.32348.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_928 (str | None; raw campsites.32348.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_929 (str | None; raw campsites.32348.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_930 (str | None; raw campsites.32348.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_931 (str | None; raw campsites.32348.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_932 (str | None; raw campsites.32348.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_933 (str | None; raw campsites.32348.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_934 (str | None; raw campsites.32348.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_935 (str | None; raw campsites.32348.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_936 (str | None; raw campsites.32348.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_937 (str | None; raw campsites.32348.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_938 (str | None; raw campsites.32348.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_939 (str | None; raw campsites.32348.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_940 (str | None; raw campsites.32348.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_941 (str | None; raw campsites.32348.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_942 (str | None; raw campsites.32348.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_943 (str | None; raw campsites.32348.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_190 (int | None; raw campsites.32348.quantities.2026-11-01T00:00:00Z): 0
  date_944 (int | None; raw campsites.32348.quantities.2026-11-02T00:00:00Z): 0
  campsites_32348_quantities_2026_11_03T00_00_00Z (int | None; raw campsites.32348.quantities.2026-11-03T00:00:00Z): 0
  price_191 (int | None; raw campsites.32348.quantities.2026-11-04T00:00:00Z): 0
  campsites_32348_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32348.quantities.2026-11-05T00:00:00Z): 0
  price_192 (int | None; raw campsites.32348.quantities.2026-11-06T00:00:00Z): 0
  price_193 (int | None; raw campsites.32348.quantities.2026-11-07T00:00:00Z): 0
  date_945 (int | None; raw campsites.32348.quantities.2026-11-08T00:00:00Z): 0
  price_194 (int | None; raw campsites.32348.quantities.2026-11-09T00:00:00Z): 0
  price_195 (int | None; raw campsites.32348.quantities.2026-11-10T00:00:00Z): 0
  price_196 (int | None; raw campsites.32348.quantities.2026-11-11T00:00:00Z): 0
  price_197 (int | None; raw campsites.32348.quantities.2026-11-12T00:00:00Z): 0
  date_946 (int | None; raw campsites.32348.quantities.2026-11-13T00:00:00Z): 0
  price_198 (int | None; raw campsites.32348.quantities.2026-11-14T00:00:00Z): 0
  price_199 (int | None; raw campsites.32348.quantities.2026-11-15T00:00:00Z): 0
  price_200 (int | None; raw campsites.32348.quantities.2026-11-16T00:00:00Z): 0
  price_201 (int | None; raw campsites.32348.quantities.2026-11-17T00:00:00Z): 0
  price_202 (int | None; raw campsites.32348.quantities.2026-11-18T00:00:00Z): 0
  campsites_32348_quantities_2026_11_19T00_00_00Z (int | None; raw campsites.32348.quantities.2026-11-19T00:00:00Z): 0
  price_203 (int | None; raw campsites.32348.quantities.2026-11-20T00:00:00Z): 0
  price_204 (int | None; raw campsites.32348.quantities.2026-11-21T00:00:00Z): 0
  price_205 (int | None; raw campsites.32348.quantities.2026-11-22T00:00:00Z): 0
  price_206 (int | None; raw campsites.32348.quantities.2026-11-23T00:00:00Z): 1
  price_207 (int | None; raw campsites.32348.quantities.2026-11-24T00:00:00Z): 1
  price_208 (int | None; raw campsites.32348.quantities.2026-11-25T00:00:00Z): 1
  price_209 (int | None; raw campsites.32348.quantities.2026-11-26T00:00:00Z): 1
  price_210 (int | None; raw campsites.32348.quantities.2026-11-27T00:00:00Z): 1
  campsites_32348_quantities_2026_11_28T00_00_00Z (int | None; raw campsites.32348.quantities.2026-11-28T00:00:00Z): 1
  price_211 (int | None; raw campsites.32348.quantities.2026-11-29T00:00:00Z): 1
  price_212 (int | None; raw campsites.32348.quantities.2026-11-30T00:00:00Z): 1
  campsites_32348_campsite_type (str | None; raw campsites.32348.campsite_type): 'STANDARD ELECTRIC'
  campsites_32348_type_of_use (str | None; raw campsites.32348.type_of_use): 'Overnight'
  campsites_32348_min_num_people (int | None; raw campsites.32348.min_num_people): 1
  campsites_32348_max_num_people (int | None; raw campsites.32348.max_num_people): 8
  rating_21 (str | None; raw campsites.32348.capacity_rating): 'Single'
  campsites_32348_hide_external (bool | None; raw campsites.32348.hide_external): False
  campsites_32348_campsite_rules (None; raw campsites.32348.campsite_rules): None
  campsites_32348_supplemental_camping (None; raw campsites.32348.supplemental_camping): None
  id_35 (str | None; raw campsites.32362.campsite_id): '32362'
  campsites_32362_site (str | None; raw campsites.32362.site): '17'
  campsites_32362_loop (str | None; raw campsites.32362.loop): 'ALPINE RIDGE '
  campsites_32362_campsite_reserve_type (str | None; raw campsites.32362.campsite_reserve_type): 'Site-Specific'
  date_947 (str | None; raw campsites.32362.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_948 (str | None; raw campsites.32362.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_949 (str | None; raw campsites.32362.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_950 (str | None; raw campsites.32362.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_951 (str | None; raw campsites.32362.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_952 (str | None; raw campsites.32362.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_953 (str | None; raw campsites.32362.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_954 (str | None; raw campsites.32362.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_955 (str | None; raw campsites.32362.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_956 (str | None; raw campsites.32362.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_957 (str | None; raw campsites.32362.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_958 (str | None; raw campsites.32362.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_959 (str | None; raw campsites.32362.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_960 (str | None; raw campsites.32362.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_961 (str | None; raw campsites.32362.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_962 (str | None; raw campsites.32362.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_963 (str | None; raw campsites.32362.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_964 (str | None; raw campsites.32362.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_965 (str | None; raw campsites.32362.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_966 (str | None; raw campsites.32362.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_967 (str | None; raw campsites.32362.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_968 (str | None; raw campsites.32362.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_969 (str | None; raw campsites.32362.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_970 (str | None; raw campsites.32362.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_971 (str | None; raw campsites.32362.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_972 (str | None; raw campsites.32362.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_973 (str | None; raw campsites.32362.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_974 (str | None; raw campsites.32362.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_975 (str | None; raw campsites.32362.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_976 (str | None; raw campsites.32362.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_977 (int | None; raw campsites.32362.quantities.2026-11-01T00:00:00Z): 1
  date_978 (int | None; raw campsites.32362.quantities.2026-11-02T00:00:00Z): 1
  price_213 (int | None; raw campsites.32362.quantities.2026-11-03T00:00:00Z): 1
  date_979 (int | None; raw campsites.32362.quantities.2026-11-04T00:00:00Z): 1
  price_214 (int | None; raw campsites.32362.quantities.2026-11-05T00:00:00Z): 1
  date_980 (int | None; raw campsites.32362.quantities.2026-11-06T00:00:00Z): 1
  date_981 (int | None; raw campsites.32362.quantities.2026-11-07T00:00:00Z): 1
  date_982 (int | None; raw campsites.32362.quantities.2026-11-08T00:00:00Z): 1
  date_983 (int | None; raw campsites.32362.quantities.2026-11-09T00:00:00Z): 1
  price_215 (int | None; raw campsites.32362.quantities.2026-11-10T00:00:00Z): 1
  price_216 (int | None; raw campsites.32362.quantities.2026-11-11T00:00:00Z): 1
  count_69 (int | None; raw campsites.32362.quantities.2026-11-12T00:00:00Z): 1
  date_984 (int | None; raw campsites.32362.quantities.2026-11-13T00:00:00Z): 1
  price_217 (int | None; raw campsites.32362.quantities.2026-11-14T00:00:00Z): 1
  date_985 (int | None; raw campsites.32362.quantities.2026-11-15T00:00:00Z): 1
  date_986 (int | None; raw campsites.32362.quantities.2026-11-16T00:00:00Z): 1
  count_70 (int | None; raw campsites.32362.quantities.2026-11-17T00:00:00Z): 1
  date_987 (int | None; raw campsites.32362.quantities.2026-11-18T00:00:00Z): 1
  date_988 (int | None; raw campsites.32362.quantities.2026-11-19T00:00:00Z): 1
  date_989 (int | None; raw campsites.32362.quantities.2026-11-20T00:00:00Z): 1
  date_990 (int | None; raw campsites.32362.quantities.2026-11-21T00:00:00Z): 1
  price_218 (int | None; raw campsites.32362.quantities.2026-11-22T00:00:00Z): 1
  date_991 (int | None; raw campsites.32362.quantities.2026-11-23T00:00:00Z): 1
  price_219 (int | None; raw campsites.32362.quantities.2026-11-24T00:00:00Z): 1
  date_992 (int | None; raw campsites.32362.quantities.2026-11-25T00:00:00Z): 1
  date_993 (int | None; raw campsites.32362.quantities.2026-11-26T00:00:00Z): 1
  date_994 (int | None; raw campsites.32362.quantities.2026-11-27T00:00:00Z): 1
  date_995 (int | None; raw campsites.32362.quantities.2026-11-28T00:00:00Z): 1
  date_996 (int | None; raw campsites.32362.quantities.2026-11-29T00:00:00Z): 1
  date_997 (int | None; raw campsites.32362.quantities.2026-11-30T00:00:00Z): 1
  campsites_32362_campsite_type (str | None; raw campsites.32362.campsite_type): 'STANDARD ELECTRIC'
  campsites_32362_type_of_use (str | None; raw campsites.32362.type_of_use): 'Overnight'
  campsites_32362_min_num_people (int | None; raw campsites.32362.min_num_people): 1
  campsites_32362_max_num_people (int | None; raw campsites.32362.max_num_people): 8
  rating_22 (str | None; raw campsites.32362.capacity_rating): 'Single'
  campsites_32362_hide_external (bool | None; raw campsites.32362.hide_external): False
  description_6 (None; raw campsites.32362.campsite_rules): None
  campsites_32362_supplemental_camping (None; raw campsites.32362.supplemental_camping): None
  id_36 (str | None; raw campsites.32385.campsite_id): '32385'
  campsites_32385_site (str | None; raw campsites.32385.site): '29'
  campsites_32385_loop (str | None; raw campsites.32385.loop): 'ALPINE RIDGE '
  campsites_32385_campsite_reserve_type (str | None; raw campsites.32385.campsite_reserve_type): 'Site-Specific'
  date_998 (str | None; raw campsites.32385.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_999 (str | None; raw campsites.32385.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1000 (str | None; raw campsites.32385.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1001 (str | None; raw campsites.32385.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1002 (str | None; raw campsites.32385.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1003 (str | None; raw campsites.32385.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1004 (str | None; raw campsites.32385.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1005 (str | None; raw campsites.32385.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1006 (str | None; raw campsites.32385.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1007 (str | None; raw campsites.32385.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1008 (str | None; raw campsites.32385.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1009 (str | None; raw campsites.32385.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1010 (str | None; raw campsites.32385.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1011 (str | None; raw campsites.32385.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1012 (str | None; raw campsites.32385.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1013 (str | None; raw campsites.32385.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1014 (str | None; raw campsites.32385.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1015 (str | None; raw campsites.32385.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1016 (str | None; raw campsites.32385.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1017 (str | None; raw campsites.32385.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1018 (str | None; raw campsites.32385.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1019 (str | None; raw campsites.32385.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1020 (str | None; raw campsites.32385.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1021 (str | None; raw campsites.32385.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1022 (str | None; raw campsites.32385.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1023 (str | None; raw campsites.32385.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1024 (str | None; raw campsites.32385.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1025 (str | None; raw campsites.32385.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1026 (str | None; raw campsites.32385.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1027 (str | None; raw campsites.32385.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_220 (int | None; raw campsites.32385.quantities.2026-11-01T00:00:00Z): 0
  date_1028 (int | None; raw campsites.32385.quantities.2026-11-02T00:00:00Z): 0
  price_221 (int | None; raw campsites.32385.quantities.2026-11-03T00:00:00Z): 0
  price_222 (int | None; raw campsites.32385.quantities.2026-11-04T00:00:00Z): 0
  price_223 (int | None; raw campsites.32385.quantities.2026-11-05T00:00:00Z): 1
  price_224 (int | None; raw campsites.32385.quantities.2026-11-06T00:00:00Z): 1
  date_1029 (int | None; raw campsites.32385.quantities.2026-11-07T00:00:00Z): 1
  date_1030 (int | None; raw campsites.32385.quantities.2026-11-08T00:00:00Z): 1
  price_225 (int | None; raw campsites.32385.quantities.2026-11-09T00:00:00Z): 1
  date_1031 (int | None; raw campsites.32385.quantities.2026-11-10T00:00:00Z): 1
  price_226 (int | None; raw campsites.32385.quantities.2026-11-11T00:00:00Z): 1
  date_1032 (int | None; raw campsites.32385.quantities.2026-11-12T00:00:00Z): 1
  price_227 (int | None; raw campsites.32385.quantities.2026-11-13T00:00:00Z): 1
  price_228 (int | None; raw campsites.32385.quantities.2026-11-14T00:00:00Z): 1
  price_229 (int | None; raw campsites.32385.quantities.2026-11-15T00:00:00Z): 1
  date_1033 (int | None; raw campsites.32385.quantities.2026-11-16T00:00:00Z): 1
  date_1034 (int | None; raw campsites.32385.quantities.2026-11-17T00:00:00Z): 1
  price_230 (int | None; raw campsites.32385.quantities.2026-11-18T00:00:00Z): 1
  date_1035 (int | None; raw campsites.32385.quantities.2026-11-19T00:00:00Z): 1
  price_231 (int | None; raw campsites.32385.quantities.2026-11-20T00:00:00Z): 0
  date_1036 (int | None; raw campsites.32385.quantities.2026-11-21T00:00:00Z): 0
  price_232 (int | None; raw campsites.32385.quantities.2026-11-22T00:00:00Z): 0
  price_233 (int | None; raw campsites.32385.quantities.2026-11-23T00:00:00Z): 0
  date_1037 (int | None; raw campsites.32385.quantities.2026-11-24T00:00:00Z): 0
  date_1038 (int | None; raw campsites.32385.quantities.2026-11-25T00:00:00Z): 0
  price_234 (int | None; raw campsites.32385.quantities.2026-11-26T00:00:00Z): 0
  price_235 (int | None; raw campsites.32385.quantities.2026-11-27T00:00:00Z): 0
  date_1039 (int | None; raw campsites.32385.quantities.2026-11-28T00:00:00Z): 0
  campsites_32385_quantities_2026_11_29T00_00_00Z (int | None; raw campsites.32385.quantities.2026-11-29T00:00:00Z): 1
  price_236 (int | None; raw campsites.32385.quantities.2026-11-30T00:00:00Z): 1
  campsites_32385_campsite_type (str | None; raw campsites.32385.campsite_type): 'STANDARD ELECTRIC'
  campsites_32385_type_of_use (str | None; raw campsites.32385.type_of_use): 'Overnight'
  campsites_32385_min_num_people (int | None; raw campsites.32385.min_num_people): 1
  campsites_32385_max_num_people (int | None; raw campsites.32385.max_num_people): 8
  rating_23 (str | None; raw campsites.32385.capacity_rating): 'Single'
  campsites_32385_hide_external (bool | None; raw campsites.32385.hide_external): False
  campsites_32385_campsite_rules (None; raw campsites.32385.campsite_rules): None
  campsites_32385_supplemental_camping (None; raw campsites.32385.supplemental_camping): None
  id_37 (str | None; raw campsites.32453.campsite_id): '32453'
  campsites_32453_site (str | None; raw campsites.32453.site): '16'
  campsites_32453_loop (str | None; raw campsites.32453.loop): 'ALPINE RIDGE '
  id_38 (str | None; raw campsites.32453.campsite_reserve_type): 'Site-Specific'
  date_1040 (str | None; raw campsites.32453.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1041 (str | None; raw campsites.32453.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1042 (str | None; raw campsites.32453.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1043 (str | None; raw campsites.32453.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1044 (str | None; raw campsites.32453.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1045 (str | None; raw campsites.32453.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1046 (str | None; raw campsites.32453.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1047 (str | None; raw campsites.32453.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1048 (str | None; raw campsites.32453.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1049 (str | None; raw campsites.32453.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1050 (str | None; raw campsites.32453.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1051 (str | None; raw campsites.32453.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1052 (str | None; raw campsites.32453.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1053 (str | None; raw campsites.32453.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1054 (str | None; raw campsites.32453.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1055 (str | None; raw campsites.32453.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1056 (str | None; raw campsites.32453.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1057 (str | None; raw campsites.32453.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1058 (str | None; raw campsites.32453.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1059 (str | None; raw campsites.32453.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1060 (str | None; raw campsites.32453.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1061 (str | None; raw campsites.32453.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1062 (str | None; raw campsites.32453.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1063 (str | None; raw campsites.32453.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1064 (str | None; raw campsites.32453.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1065 (str | None; raw campsites.32453.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1066 (str | None; raw campsites.32453.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1067 (str | None; raw campsites.32453.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1068 (str | None; raw campsites.32453.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1069 (str | None; raw campsites.32453.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1070 (int | None; raw campsites.32453.quantities.2026-11-01T00:00:00Z): 1
  count_71 (int | None; raw campsites.32453.quantities.2026-11-02T00:00:00Z): 1
  price_237 (int | None; raw campsites.32453.quantities.2026-11-03T00:00:00Z): 1
  date_1071 (int | None; raw campsites.32453.quantities.2026-11-04T00:00:00Z): 1
  date_1072 (int | None; raw campsites.32453.quantities.2026-11-05T00:00:00Z): 1
  price_238 (int | None; raw campsites.32453.quantities.2026-11-06T00:00:00Z): 1
  price_239 (int | None; raw campsites.32453.quantities.2026-11-07T00:00:00Z): 1
  price_240 (int | None; raw campsites.32453.quantities.2026-11-08T00:00:00Z): 1
  price_241 (int | None; raw campsites.32453.quantities.2026-11-09T00:00:00Z): 1
  price_242 (int | None; raw campsites.32453.quantities.2026-11-10T00:00:00Z): 1
  date_1073 (int | None; raw campsites.32453.quantities.2026-11-11T00:00:00Z): 1
  price_243 (int | None; raw campsites.32453.quantities.2026-11-12T00:00:00Z): 1
  price_244 (int | None; raw campsites.32453.quantities.2026-11-13T00:00:00Z): 1
  price_245 (int | None; raw campsites.32453.quantities.2026-11-14T00:00:00Z): 1
  price_246 (int | None; raw campsites.32453.quantities.2026-11-15T00:00:00Z): 1
  price_247 (int | None; raw campsites.32453.quantities.2026-11-16T00:00:00Z): 1
  price_248 (int | None; raw campsites.32453.quantities.2026-11-17T00:00:00Z): 1
  date_1074 (int | None; raw campsites.32453.quantities.2026-11-18T00:00:00Z): 1
  count_72 (int | None; raw campsites.32453.quantities.2026-11-19T00:00:00Z): 1
  date_1075 (int | None; raw campsites.32453.quantities.2026-11-20T00:00:00Z): 1
  price_249 (int | None; raw campsites.32453.quantities.2026-11-21T00:00:00Z): 1
  price_250 (int | None; raw campsites.32453.quantities.2026-11-22T00:00:00Z): 1
  price_251 (int | None; raw campsites.32453.quantities.2026-11-23T00:00:00Z): 1
  price_252 (int | None; raw campsites.32453.quantities.2026-11-24T00:00:00Z): 1
  price_253 (int | None; raw campsites.32453.quantities.2026-11-25T00:00:00Z): 1
  date_1076 (int | None; raw campsites.32453.quantities.2026-11-26T00:00:00Z): 1
  price_254 (int | None; raw campsites.32453.quantities.2026-11-27T00:00:00Z): 1
  price_255 (int | None; raw campsites.32453.quantities.2026-11-28T00:00:00Z): 1
  price_256 (int | None; raw campsites.32453.quantities.2026-11-29T00:00:00Z): 1
  price_257 (int | None; raw campsites.32453.quantities.2026-11-30T00:00:00Z): 1
  campsites_32453_campsite_type (str | None; raw campsites.32453.campsite_type): 'STANDARD ELECTRIC'
  campsites_32453_type_of_use (str | None; raw campsites.32453.type_of_use): 'Overnight'
  campsites_32453_min_num_people (int | None; raw campsites.32453.min_num_people): 1
  campsites_32453_max_num_people (int | None; raw campsites.32453.max_num_people): 8
  rating_24 (str | None; raw campsites.32453.capacity_rating): 'Single'
  campsites_32453_hide_external (bool | None; raw campsites.32453.hide_external): False
  campsites_32453_campsite_rules (None; raw campsites.32453.campsite_rules): None
  campsites_32453_supplemental_camping (None; raw campsites.32453.supplemental_camping): None
  id_39 (str | None; raw campsites.32458.campsite_id): '32458'
  campsites_32458_site (str | None; raw campsites.32458.site): '38'
  campsites_32458_loop (str | None; raw campsites.32458.loop): 'ALPINE RIDGE '
  campsites_32458_campsite_reserve_type (str | None; raw campsites.32458.campsite_reserve_type): 'Site-Specific'
  date_1077 (str | None; raw campsites.32458.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1078 (str | None; raw campsites.32458.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1079 (str | None; raw campsites.32458.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1080 (str | None; raw campsites.32458.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1081 (str | None; raw campsites.32458.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1082 (str | None; raw campsites.32458.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1083 (str | None; raw campsites.32458.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1084 (str | None; raw campsites.32458.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1085 (str | None; raw campsites.32458.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1086 (str | None; raw campsites.32458.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1087 (str | None; raw campsites.32458.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1088 (str | None; raw campsites.32458.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1089 (str | None; raw campsites.32458.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1090 (str | None; raw campsites.32458.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1091 (str | None; raw campsites.32458.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1092 (str | None; raw campsites.32458.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1093 (str | None; raw campsites.32458.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1094 (str | None; raw campsites.32458.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1095 (str | None; raw campsites.32458.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1096 (str | None; raw campsites.32458.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1097 (str | None; raw campsites.32458.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1098 (str | None; raw campsites.32458.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_1099 (str | None; raw campsites.32458.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_1100 (str | None; raw campsites.32458.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_1101 (str | None; raw campsites.32458.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_1102 (str | None; raw campsites.32458.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_1103 (str | None; raw campsites.32458.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_1104 (str | None; raw campsites.32458.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_1105 (str | None; raw campsites.32458.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1106 (str | None; raw campsites.32458.availabilities.2026-11-30T00:00:00Z): 'Available'
  campsites_32458_quantities_2026_11_01T00_00_00Z (int | None; raw campsites.32458.quantities.2026-11-01T00:00:00Z): 1
  price_258 (int | None; raw campsites.32458.quantities.2026-11-02T00:00:00Z): 1
  price_259 (int | None; raw campsites.32458.quantities.2026-11-03T00:00:00Z): 1
  price_260 (int | None; raw campsites.32458.quantities.2026-11-04T00:00:00Z): 1
  count_73 (int | None; raw campsites.32458.quantities.2026-11-05T00:00:00Z): 1
  price_261 (int | None; raw campsites.32458.quantities.2026-11-06T00:00:00Z): 1
  price_262 (int | None; raw campsites.32458.quantities.2026-11-07T00:00:00Z): 1
  campsites_32458_quantities_2026_11_08T00_00_00Z (int | None; raw campsites.32458.quantities.2026-11-08T00:00:00Z): 1
  campsites_32458_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32458.quantities.2026-11-09T00:00:00Z): 1
  price_263 (int | None; raw campsites.32458.quantities.2026-11-10T00:00:00Z): 1
  date_1107 (int | None; raw campsites.32458.quantities.2026-11-11T00:00:00Z): 1
  price_264 (int | None; raw campsites.32458.quantities.2026-11-12T00:00:00Z): 0
  count_74 (int | None; raw campsites.32458.quantities.2026-11-13T00:00:00Z): 0
  count_75 (int | None; raw campsites.32458.quantities.2026-11-14T00:00:00Z): 0
  price_265 (int | None; raw campsites.32458.quantities.2026-11-15T00:00:00Z): 1
  price_266 (int | None; raw campsites.32458.quantities.2026-11-16T00:00:00Z): 1
  date_1108 (int | None; raw campsites.32458.quantities.2026-11-17T00:00:00Z): 1
  price_267 (int | None; raw campsites.32458.quantities.2026-11-18T00:00:00Z): 1
  price_268 (int | None; raw campsites.32458.quantities.2026-11-19T00:00:00Z): 1
  date_1109 (int | None; raw campsites.32458.quantities.2026-11-20T00:00:00Z): 0
  price_269 (int | None; raw campsites.32458.quantities.2026-11-21T00:00:00Z): 0
  price_270 (int | None; raw campsites.32458.quantities.2026-11-22T00:00:00Z): 1
  campsites_32458_quantities_2026_11_23T00_00_00Z (int | None; raw campsites.32458.quantities.2026-11-23T00:00:00Z): 1
  date_1110 (int | None; raw campsites.32458.quantities.2026-11-24T00:00:00Z): 1
  price_271 (int | None; raw campsites.32458.quantities.2026-11-25T00:00:00Z): 1
  price_272 (int | None; raw campsites.32458.quantities.2026-11-26T00:00:00Z): 1
  price_273 (int | None; raw campsites.32458.quantities.2026-11-27T00:00:00Z): 1
  date_1111 (int | None; raw campsites.32458.quantities.2026-11-28T00:00:00Z): 1
  price_274 (int | None; raw campsites.32458.quantities.2026-11-29T00:00:00Z): 1
  price_275 (int | None; raw campsites.32458.quantities.2026-11-30T00:00:00Z): 1
  campsites_32458_campsite_type (str | None; raw campsites.32458.campsite_type): 'STANDARD ELECTRIC'
  campsites_32458_type_of_use (str | None; raw campsites.32458.type_of_use): 'Overnight'
  campsites_32458_min_num_people (int | None; raw campsites.32458.min_num_people): 1
  campsites_32458_max_num_people (int | None; raw campsites.32458.max_num_people): 8
  rating_25 (str | None; raw campsites.32458.capacity_rating): 'Single'
  campsites_32458_hide_external (bool | None; raw campsites.32458.hide_external): False
  description_7 (None; raw campsites.32458.campsite_rules): None
  campsites_32458_supplemental_camping (None; raw campsites.32458.supplemental_camping): None
  id_40 (str | None; raw campsites.32459.campsite_id): '32459'
  campsites_32459_site (str | None; raw campsites.32459.site): '12'
  campsites_32459_loop (str | None; raw campsites.32459.loop): 'ALPINE RIDGE '
  id_41 (str | None; raw campsites.32459.campsite_reserve_type): 'Site-Specific'
  date_1112 (str | None; raw campsites.32459.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1113 (str | None; raw campsites.32459.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1114 (str | None; raw campsites.32459.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1115 (str | None; raw campsites.32459.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1116 (str | None; raw campsites.32459.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1117 (str | None; raw campsites.32459.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1118 (str | None; raw campsites.32459.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1119 (str | None; raw campsites.32459.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1120 (str | None; raw campsites.32459.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1121 (str | None; raw campsites.32459.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1122 (str | None; raw campsites.32459.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1123 (str | None; raw campsites.32459.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1124 (str | None; raw campsites.32459.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1125 (str | None; raw campsites.32459.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1126 (str | None; raw campsites.32459.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1127 (str | None; raw campsites.32459.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1128 (str | None; raw campsites.32459.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1129 (str | None; raw campsites.32459.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1130 (str | None; raw campsites.32459.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1131 (str | None; raw campsites.32459.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1132 (str | None; raw campsites.32459.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1133 (str | None; raw campsites.32459.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1134 (str | None; raw campsites.32459.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1135 (str | None; raw campsites.32459.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1136 (str | None; raw campsites.32459.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1137 (str | None; raw campsites.32459.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1138 (str | None; raw campsites.32459.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1139 (str | None; raw campsites.32459.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1140 (str | None; raw campsites.32459.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1141 (str | None; raw campsites.32459.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1142 (int | None; raw campsites.32459.quantities.2026-11-01T00:00:00Z): 1
  date_1143 (int | None; raw campsites.32459.quantities.2026-11-02T00:00:00Z): 1
  date_1144 (int | None; raw campsites.32459.quantities.2026-11-03T00:00:00Z): 1
  price_276 (int | None; raw campsites.32459.quantities.2026-11-04T00:00:00Z): 1
  price_277 (int | None; raw campsites.32459.quantities.2026-11-05T00:00:00Z): 1
  date_1145 (int | None; raw campsites.32459.quantities.2026-11-06T00:00:00Z): 1
  date_1146 (int | None; raw campsites.32459.quantities.2026-11-07T00:00:00Z): 1
  price_278 (int | None; raw campsites.32459.quantities.2026-11-08T00:00:00Z): 1
  campsites_32459_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32459.quantities.2026-11-09T00:00:00Z): 1
  date_1147 (int | None; raw campsites.32459.quantities.2026-11-10T00:00:00Z): 1
  date_1148 (int | None; raw campsites.32459.quantities.2026-11-11T00:00:00Z): 1
  date_1149 (int | None; raw campsites.32459.quantities.2026-11-12T00:00:00Z): 1
  date_1150 (int | None; raw campsites.32459.quantities.2026-11-13T00:00:00Z): 1
  date_1151 (int | None; raw campsites.32459.quantities.2026-11-14T00:00:00Z): 1
  price_279 (int | None; raw campsites.32459.quantities.2026-11-15T00:00:00Z): 1
  price_280 (int | None; raw campsites.32459.quantities.2026-11-16T00:00:00Z): 1
  date_1152 (int | None; raw campsites.32459.quantities.2026-11-17T00:00:00Z): 1
  campsites_32459_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32459.quantities.2026-11-18T00:00:00Z): 1
  price_281 (int | None; raw campsites.32459.quantities.2026-11-19T00:00:00Z): 1
  date_1153 (int | None; raw campsites.32459.quantities.2026-11-20T00:00:00Z): 1
  date_1154 (int | None; raw campsites.32459.quantities.2026-11-21T00:00:00Z): 1
  date_1155 (int | None; raw campsites.32459.quantities.2026-11-22T00:00:00Z): 1
  price_282 (int | None; raw campsites.32459.quantities.2026-11-23T00:00:00Z): 1
  date_1156 (int | None; raw campsites.32459.quantities.2026-11-24T00:00:00Z): 1
  price_283 (int | None; raw campsites.32459.quantities.2026-11-25T00:00:00Z): 1
  price_284 (int | None; raw campsites.32459.quantities.2026-11-26T00:00:00Z): 1
  price_285 (int | None; raw campsites.32459.quantities.2026-11-27T00:00:00Z): 1
  date_1157 (int | None; raw campsites.32459.quantities.2026-11-28T00:00:00Z): 1
  price_286 (int | None; raw campsites.32459.quantities.2026-11-29T00:00:00Z): 1
  count_76 (int | None; raw campsites.32459.quantities.2026-11-30T00:00:00Z): 1
  campsites_32459_campsite_type (str | None; raw campsites.32459.campsite_type): 'STANDARD ELECTRIC'
  campsites_32459_type_of_use (str | None; raw campsites.32459.type_of_use): 'Overnight'
  campsites_32459_min_num_people (int | None; raw campsites.32459.min_num_people): 1
  campsites_32459_max_num_people (int | None; raw campsites.32459.max_num_people): 8
  rating_26 (str | None; raw campsites.32459.capacity_rating): 'Single'
  campsites_32459_hide_external (bool | None; raw campsites.32459.hide_external): False
  description_8 (None; raw campsites.32459.campsite_rules): None
  campsites_32459_supplemental_camping (None; raw campsites.32459.supplemental_camping): None
  id_42 (str | None; raw campsites.32475.campsite_id): '32475'
  campsites_32475_site (str | None; raw campsites.32475.site): '04'
  campsites_32475_loop (str | None; raw campsites.32475.loop): 'ALPINE RIDGE '
  id_43 (str | None; raw campsites.32475.campsite_reserve_type): 'Site-Specific'
  date_1158 (str | None; raw campsites.32475.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1159 (str | None; raw campsites.32475.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1160 (str | None; raw campsites.32475.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1161 (str | None; raw campsites.32475.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1162 (str | None; raw campsites.32475.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1163 (str | None; raw campsites.32475.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1164 (str | None; raw campsites.32475.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1165 (str | None; raw campsites.32475.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1166 (str | None; raw campsites.32475.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1167 (str | None; raw campsites.32475.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1168 (str | None; raw campsites.32475.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1169 (str | None; raw campsites.32475.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1170 (str | None; raw campsites.32475.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1171 (str | None; raw campsites.32475.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1172 (str | None; raw campsites.32475.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1173 (str | None; raw campsites.32475.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1174 (str | None; raw campsites.32475.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1175 (str | None; raw campsites.32475.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1176 (str | None; raw campsites.32475.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1177 (str | None; raw campsites.32475.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1178 (str | None; raw campsites.32475.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1179 (str | None; raw campsites.32475.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1180 (str | None; raw campsites.32475.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1181 (str | None; raw campsites.32475.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1182 (str | None; raw campsites.32475.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1183 (str | None; raw campsites.32475.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1184 (str | None; raw campsites.32475.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1185 (str | None; raw campsites.32475.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1186 (str | None; raw campsites.32475.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1187 (str | None; raw campsites.32475.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1188 (int | None; raw campsites.32475.quantities.2026-11-01T00:00:00Z): 1
  date_1189 (int | None; raw campsites.32475.quantities.2026-11-02T00:00:00Z): 1
  campsites_32475_quantities_2026_11_03T00_00_00Z (int | None; raw campsites.32475.quantities.2026-11-03T00:00:00Z): 1
  date_1190 (int | None; raw campsites.32475.quantities.2026-11-04T00:00:00Z): 1
  campsites_32475_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32475.quantities.2026-11-05T00:00:00Z): 1
  price_287 (int | None; raw campsites.32475.quantities.2026-11-06T00:00:00Z): 1
  price_288 (int | None; raw campsites.32475.quantities.2026-11-07T00:00:00Z): 1
  price_289 (int | None; raw campsites.32475.quantities.2026-11-08T00:00:00Z): 1
  date_1191 (int | None; raw campsites.32475.quantities.2026-11-09T00:00:00Z): 1
  campsites_32475_quantities_2026_11_10T00_00_00Z (int | None; raw campsites.32475.quantities.2026-11-10T00:00:00Z): 1
  price_290 (int | None; raw campsites.32475.quantities.2026-11-11T00:00:00Z): 1
  date_1192 (int | None; raw campsites.32475.quantities.2026-11-12T00:00:00Z): 1
  date_1193 (int | None; raw campsites.32475.quantities.2026-11-13T00:00:00Z): 1
  price_291 (int | None; raw campsites.32475.quantities.2026-11-14T00:00:00Z): 1
  date_1194 (int | None; raw campsites.32475.quantities.2026-11-15T00:00:00Z): 1
  price_292 (int | None; raw campsites.32475.quantities.2026-11-16T00:00:00Z): 1
  price_293 (int | None; raw campsites.32475.quantities.2026-11-17T00:00:00Z): 1
  campsites_32475_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32475.quantities.2026-11-18T00:00:00Z): 1
  price_294 (int | None; raw campsites.32475.quantities.2026-11-19T00:00:00Z): 1
  price_295 (int | None; raw campsites.32475.quantities.2026-11-20T00:00:00Z): 1
  price_296 (int | None; raw campsites.32475.quantities.2026-11-21T00:00:00Z): 1
  date_1195 (int | None; raw campsites.32475.quantities.2026-11-22T00:00:00Z): 1
  date_1196 (int | None; raw campsites.32475.quantities.2026-11-23T00:00:00Z): 1
  date_1197 (int | None; raw campsites.32475.quantities.2026-11-24T00:00:00Z): 1
  date_1198 (int | None; raw campsites.32475.quantities.2026-11-25T00:00:00Z): 1
  date_1199 (int | None; raw campsites.32475.quantities.2026-11-26T00:00:00Z): 1
  date_1200 (int | None; raw campsites.32475.quantities.2026-11-27T00:00:00Z): 1
  date_1201 (int | None; raw campsites.32475.quantities.2026-11-28T00:00:00Z): 1
  date_1202 (int | None; raw campsites.32475.quantities.2026-11-29T00:00:00Z): 1
  date_1203 (int | None; raw campsites.32475.quantities.2026-11-30T00:00:00Z): 1
  campsites_32475_campsite_type (str | None; raw campsites.32475.campsite_type): 'STANDARD ELECTRIC'
  campsites_32475_type_of_use (str | None; raw campsites.32475.type_of_use): 'Overnight'
  campsites_32475_min_num_people (int | None; raw campsites.32475.min_num_people): 1
  campsites_32475_max_num_people (int | None; raw campsites.32475.max_num_people): 8
  rating_27 (str | None; raw campsites.32475.capacity_rating): 'Single'
  campsites_32475_hide_external (bool | None; raw campsites.32475.hide_external): False
  campsites_32475_campsite_rules (None; raw campsites.32475.campsite_rules): None
  campsites_32475_supplemental_camping (None; raw campsites.32475.supplemental_camping): None
  id_44 (str | None; raw campsites.32476.campsite_id): '32476'
  campsites_32476_site (str | None; raw campsites.32476.site): '37'
  campsites_32476_loop (str | None; raw campsites.32476.loop): 'ALPINE RIDGE '
  campsites_32476_campsite_reserve_type (str | None; raw campsites.32476.campsite_reserve_type): 'Site-Specific'
  date_1204 (str | None; raw campsites.32476.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1205 (str | None; raw campsites.32476.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1206 (str | None; raw campsites.32476.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1207 (str | None; raw campsites.32476.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1208 (str | None; raw campsites.32476.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1209 (str | None; raw campsites.32476.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1210 (str | None; raw campsites.32476.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1211 (str | None; raw campsites.32476.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1212 (str | None; raw campsites.32476.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1213 (str | None; raw campsites.32476.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1214 (str | None; raw campsites.32476.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1215 (str | None; raw campsites.32476.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1216 (str | None; raw campsites.32476.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1217 (str | None; raw campsites.32476.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1218 (str | None; raw campsites.32476.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1219 (str | None; raw campsites.32476.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1220 (str | None; raw campsites.32476.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1221 (str | None; raw campsites.32476.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1222 (str | None; raw campsites.32476.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1223 (str | None; raw campsites.32476.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1224 (str | None; raw campsites.32476.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1225 (str | None; raw campsites.32476.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1226 (str | None; raw campsites.32476.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1227 (str | None; raw campsites.32476.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1228 (str | None; raw campsites.32476.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1229 (str | None; raw campsites.32476.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1230 (str | None; raw campsites.32476.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1231 (str | None; raw campsites.32476.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1232 (str | None; raw campsites.32476.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1233 (str | None; raw campsites.32476.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1234 (int | None; raw campsites.32476.quantities.2026-11-01T00:00:00Z): 1
  date_1235 (int | None; raw campsites.32476.quantities.2026-11-02T00:00:00Z): 1
  date_1236 (int | None; raw campsites.32476.quantities.2026-11-03T00:00:00Z): 1
  date_1237 (int | None; raw campsites.32476.quantities.2026-11-04T00:00:00Z): 1
  date_1238 (int | None; raw campsites.32476.quantities.2026-11-05T00:00:00Z): 1
  price_297 (int | None; raw campsites.32476.quantities.2026-11-06T00:00:00Z): 1
  date_1239 (int | None; raw campsites.32476.quantities.2026-11-07T00:00:00Z): 1
  date_1240 (int | None; raw campsites.32476.quantities.2026-11-08T00:00:00Z): 1
  campsites_32476_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32476.quantities.2026-11-09T00:00:00Z): 1
  price_298 (int | None; raw campsites.32476.quantities.2026-11-10T00:00:00Z): 1
  date_1241 (int | None; raw campsites.32476.quantities.2026-11-11T00:00:00Z): 1
  date_1242 (int | None; raw campsites.32476.quantities.2026-11-12T00:00:00Z): 1
  date_1243 (int | None; raw campsites.32476.quantities.2026-11-13T00:00:00Z): 1
  date_1244 (int | None; raw campsites.32476.quantities.2026-11-14T00:00:00Z): 1
  date_1245 (int | None; raw campsites.32476.quantities.2026-11-15T00:00:00Z): 1
  date_1246 (int | None; raw campsites.32476.quantities.2026-11-16T00:00:00Z): 1
  date_1247 (int | None; raw campsites.32476.quantities.2026-11-17T00:00:00Z): 1
  date_1248 (int | None; raw campsites.32476.quantities.2026-11-18T00:00:00Z): 1
  date_1249 (int | None; raw campsites.32476.quantities.2026-11-19T00:00:00Z): 1
  price_299 (int | None; raw campsites.32476.quantities.2026-11-20T00:00:00Z): 0
  price_300 (int | None; raw campsites.32476.quantities.2026-11-21T00:00:00Z): 0
  date_1250 (int | None; raw campsites.32476.quantities.2026-11-22T00:00:00Z): 0
  date_1251 (int | None; raw campsites.32476.quantities.2026-11-23T00:00:00Z): 0
  date_1252 (int | None; raw campsites.32476.quantities.2026-11-24T00:00:00Z): 0
  date_1253 (int | None; raw campsites.32476.quantities.2026-11-25T00:00:00Z): 0
  date_1254 (int | None; raw campsites.32476.quantities.2026-11-26T00:00:00Z): 0
  date_1255 (int | None; raw campsites.32476.quantities.2026-11-27T00:00:00Z): 0
  date_1256 (int | None; raw campsites.32476.quantities.2026-11-28T00:00:00Z): 0
  date_1257 (int | None; raw campsites.32476.quantities.2026-11-29T00:00:00Z): 1
  price_301 (int | None; raw campsites.32476.quantities.2026-11-30T00:00:00Z): 1
  campsites_32476_campsite_type (str | None; raw campsites.32476.campsite_type): 'STANDARD ELECTRIC'
  campsites_32476_type_of_use (str | None; raw campsites.32476.type_of_use): 'Overnight'
  campsites_32476_min_num_people (int | None; raw campsites.32476.min_num_people): 1
  campsites_32476_max_num_people (int | None; raw campsites.32476.max_num_people): 8
  rating_28 (str | None; raw campsites.32476.capacity_rating): 'Single'
  campsites_32476_hide_external (bool | None; raw campsites.32476.hide_external): False
  description_9 (None; raw campsites.32476.campsite_rules): None
  campsites_32476_supplemental_camping (None; raw campsites.32476.supplemental_camping): None
  id_45 (str | None; raw campsites.32503.campsite_id): '32503'
  campsites_32503_site (str | None; raw campsites.32503.site): '18'
  campsites_32503_loop (str | None; raw campsites.32503.loop): 'ALPINE RIDGE '
  campsites_32503_campsite_reserve_type (str | None; raw campsites.32503.campsite_reserve_type): 'Site-Specific'
  date_1258 (str | None; raw campsites.32503.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1259 (str | None; raw campsites.32503.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1260 (str | None; raw campsites.32503.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1261 (str | None; raw campsites.32503.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1262 (str | None; raw campsites.32503.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1263 (str | None; raw campsites.32503.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1264 (str | None; raw campsites.32503.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1265 (str | None; raw campsites.32503.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1266 (str | None; raw campsites.32503.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1267 (str | None; raw campsites.32503.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1268 (str | None; raw campsites.32503.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1269 (str | None; raw campsites.32503.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1270 (str | None; raw campsites.32503.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1271 (str | None; raw campsites.32503.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1272 (str | None; raw campsites.32503.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1273 (str | None; raw campsites.32503.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1274 (str | None; raw campsites.32503.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1275 (str | None; raw campsites.32503.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1276 (str | None; raw campsites.32503.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1277 (str | None; raw campsites.32503.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1278 (str | None; raw campsites.32503.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1279 (str | None; raw campsites.32503.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1280 (str | None; raw campsites.32503.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1281 (str | None; raw campsites.32503.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1282 (str | None; raw campsites.32503.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1283 (str | None; raw campsites.32503.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1284 (str | None; raw campsites.32503.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1285 (str | None; raw campsites.32503.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1286 (str | None; raw campsites.32503.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1287 (str | None; raw campsites.32503.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1288 (int | None; raw campsites.32503.quantities.2026-11-01T00:00:00Z): 1
  date_1289 (int | None; raw campsites.32503.quantities.2026-11-02T00:00:00Z): 1
  date_1290 (int | None; raw campsites.32503.quantities.2026-11-03T00:00:00Z): 1
  price_302 (int | None; raw campsites.32503.quantities.2026-11-04T00:00:00Z): 1
  date_1291 (int | None; raw campsites.32503.quantities.2026-11-05T00:00:00Z): 1
  count_77 (int | None; raw campsites.32503.quantities.2026-11-06T00:00:00Z): 1
  campsites_32503_quantities_2026_11_07T00_00_00Z (int | None; raw campsites.32503.quantities.2026-11-07T00:00:00Z): 1
  count_78 (int | None; raw campsites.32503.quantities.2026-11-08T00:00:00Z): 1
  date_1292 (int | None; raw campsites.32503.quantities.2026-11-09T00:00:00Z): 1
  campsites_32503_quantities_2026_11_10T00_00_00Z (int | None; raw campsites.32503.quantities.2026-11-10T00:00:00Z): 1
  date_1293 (int | None; raw campsites.32503.quantities.2026-11-11T00:00:00Z): 1
  date_1294 (int | None; raw campsites.32503.quantities.2026-11-12T00:00:00Z): 1
  price_303 (int | None; raw campsites.32503.quantities.2026-11-13T00:00:00Z): 1
  date_1295 (int | None; raw campsites.32503.quantities.2026-11-14T00:00:00Z): 1
  campsites_32503_quantities_2026_11_15T00_00_00Z (int | None; raw campsites.32503.quantities.2026-11-15T00:00:00Z): 1
  date_1296 (int | None; raw campsites.32503.quantities.2026-11-16T00:00:00Z): 1
  date_1297 (int | None; raw campsites.32503.quantities.2026-11-17T00:00:00Z): 1
  campsites_32503_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32503.quantities.2026-11-18T00:00:00Z): 1
  date_1298 (int | None; raw campsites.32503.quantities.2026-11-19T00:00:00Z): 1
  date_1299 (int | None; raw campsites.32503.quantities.2026-11-20T00:00:00Z): 1
  price_304 (int | None; raw campsites.32503.quantities.2026-11-21T00:00:00Z): 1
  date_1300 (int | None; raw campsites.32503.quantities.2026-11-22T00:00:00Z): 1
  price_305 (int | None; raw campsites.32503.quantities.2026-11-23T00:00:00Z): 1
  price_306 (int | None; raw campsites.32503.quantities.2026-11-24T00:00:00Z): 1
  date_1301 (int | None; raw campsites.32503.quantities.2026-11-25T00:00:00Z): 1
  date_1302 (int | None; raw campsites.32503.quantities.2026-11-26T00:00:00Z): 1
  date_1303 (int | None; raw campsites.32503.quantities.2026-11-27T00:00:00Z): 1
  date_1304 (int | None; raw campsites.32503.quantities.2026-11-28T00:00:00Z): 1
  price_307 (int | None; raw campsites.32503.quantities.2026-11-29T00:00:00Z): 1
  campsites_32503_quantities_2026_11_30T00_00_00Z (int | None; raw campsites.32503.quantities.2026-11-30T00:00:00Z): 1
  campsites_32503_campsite_type (str | None; raw campsites.32503.campsite_type): 'STANDARD ELECTRIC'
  campsites_32503_type_of_use (str | None; raw campsites.32503.type_of_use): 'Overnight'
  campsites_32503_min_num_people (int | None; raw campsites.32503.min_num_people): 1
  campsites_32503_max_num_people (int | None; raw campsites.32503.max_num_people): 8
  rating_29 (str | None; raw campsites.32503.capacity_rating): 'Single'
  campsites_32503_hide_external (bool | None; raw campsites.32503.hide_external): False
  description_10 (None; raw campsites.32503.campsite_rules): None
  campsites_32503_supplemental_camping (None; raw campsites.32503.supplemental_camping): None
  id_46 (str | None; raw campsites.32508.campsite_id): '32508'
  campsites_32508_site (str | None; raw campsites.32508.site): '36'
  campsites_32508_loop (str | None; raw campsites.32508.loop): 'ALPINE RIDGE '
  campsites_32508_campsite_reserve_type (str | None; raw campsites.32508.campsite_reserve_type): 'Site-Specific'
  date_1305 (str | None; raw campsites.32508.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1306 (str | None; raw campsites.32508.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1307 (str | None; raw campsites.32508.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1308 (str | None; raw campsites.32508.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1309 (str | None; raw campsites.32508.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1310 (str | None; raw campsites.32508.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1311 (str | None; raw campsites.32508.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1312 (str | None; raw campsites.32508.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1313 (str | None; raw campsites.32508.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1314 (str | None; raw campsites.32508.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1315 (str | None; raw campsites.32508.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1316 (str | None; raw campsites.32508.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1317 (str | None; raw campsites.32508.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1318 (str | None; raw campsites.32508.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1319 (str | None; raw campsites.32508.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1320 (str | None; raw campsites.32508.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_1321 (str | None; raw campsites.32508.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_1322 (str | None; raw campsites.32508.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_1323 (str | None; raw campsites.32508.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_1324 (str | None; raw campsites.32508.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1325 (str | None; raw campsites.32508.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1326 (str | None; raw campsites.32508.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1327 (str | None; raw campsites.32508.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1328 (str | None; raw campsites.32508.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1329 (str | None; raw campsites.32508.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1330 (str | None; raw campsites.32508.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1331 (str | None; raw campsites.32508.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1332 (str | None; raw campsites.32508.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1333 (str | None; raw campsites.32508.availabilities.2026-11-29T00:00:00Z): 'Reserved'
  date_1334 (str | None; raw campsites.32508.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1335 (int | None; raw campsites.32508.quantities.2026-11-01T00:00:00Z): 1
  date_1336 (int | None; raw campsites.32508.quantities.2026-11-02T00:00:00Z): 1
  price_308 (int | None; raw campsites.32508.quantities.2026-11-03T00:00:00Z): 1
  date_1337 (int | None; raw campsites.32508.quantities.2026-11-04T00:00:00Z): 1
  price_309 (int | None; raw campsites.32508.quantities.2026-11-05T00:00:00Z): 1
  date_1338 (int | None; raw campsites.32508.quantities.2026-11-06T00:00:00Z): 1
  date_1339 (int | None; raw campsites.32508.quantities.2026-11-07T00:00:00Z): 1
  price_310 (int | None; raw campsites.32508.quantities.2026-11-08T00:00:00Z): 1
  date_1340 (int | None; raw campsites.32508.quantities.2026-11-09T00:00:00Z): 1
  date_1341 (int | None; raw campsites.32508.quantities.2026-11-10T00:00:00Z): 1
  price_311 (int | None; raw campsites.32508.quantities.2026-11-11T00:00:00Z): 1
  date_1342 (int | None; raw campsites.32508.quantities.2026-11-12T00:00:00Z): 1
  date_1343 (int | None; raw campsites.32508.quantities.2026-11-13T00:00:00Z): 1
  date_1344 (int | None; raw campsites.32508.quantities.2026-11-14T00:00:00Z): 1
  price_312 (int | None; raw campsites.32508.quantities.2026-11-15T00:00:00Z): 1
  date_1345 (int | None; raw campsites.32508.quantities.2026-11-16T00:00:00Z): 0
  date_1346 (int | None; raw campsites.32508.quantities.2026-11-17T00:00:00Z): 0
  date_1347 (int | None; raw campsites.32508.quantities.2026-11-18T00:00:00Z): 0
  date_1348 (int | None; raw campsites.32508.quantities.2026-11-19T00:00:00Z): 0
  date_1349 (int | None; raw campsites.32508.quantities.2026-11-20T00:00:00Z): 0
  date_1350 (int | None; raw campsites.32508.quantities.2026-11-21T00:00:00Z): 0
  date_1351 (int | None; raw campsites.32508.quantities.2026-11-22T00:00:00Z): 0
  price_313 (int | None; raw campsites.32508.quantities.2026-11-23T00:00:00Z): 0
  price_314 (int | None; raw campsites.32508.quantities.2026-11-24T00:00:00Z): 0
  date_1352 (int | None; raw campsites.32508.quantities.2026-11-25T00:00:00Z): 0
  date_1353 (int | None; raw campsites.32508.quantities.2026-11-26T00:00:00Z): 0
  date_1354 (int | None; raw campsites.32508.quantities.2026-11-27T00:00:00Z): 0
  date_1355 (int | None; raw campsites.32508.quantities.2026-11-28T00:00:00Z): 0
  date_1356 (int | None; raw campsites.32508.quantities.2026-11-29T00:00:00Z): 0
  date_1357 (int | None; raw campsites.32508.quantities.2026-11-30T00:00:00Z): 1
  campsites_32508_campsite_type (str | None; raw campsites.32508.campsite_type): 'STANDARD ELECTRIC'
  campsites_32508_type_of_use (str | None; raw campsites.32508.type_of_use): 'Overnight'
  campsites_32508_min_num_people (int | None; raw campsites.32508.min_num_people): 1
  campsites_32508_max_num_people (int | None; raw campsites.32508.max_num_people): 8
  rating_30 (str | None; raw campsites.32508.capacity_rating): 'Single'
  campsites_32508_hide_external (bool | None; raw campsites.32508.hide_external): False
  description_11 (None; raw campsites.32508.campsite_rules): None
  campsites_32508_supplemental_camping (None; raw campsites.32508.supplemental_camping): None
  id_47 (str | None; raw campsites.32515.campsite_id): '32515'
  campsites_32515_site (str | None; raw campsites.32515.site): '01'
  campsites_32515_loop (str | None; raw campsites.32515.loop): 'ALPINE RIDGE '
  campsites_32515_campsite_reserve_type (str | None; raw campsites.32515.campsite_reserve_type): 'Site-Specific'
  date_1358 (str | None; raw campsites.32515.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1359 (str | None; raw campsites.32515.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1360 (str | None; raw campsites.32515.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1361 (str | None; raw campsites.32515.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1362 (str | None; raw campsites.32515.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1363 (str | None; raw campsites.32515.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1364 (str | None; raw campsites.32515.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1365 (str | None; raw campsites.32515.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1366 (str | None; raw campsites.32515.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1367 (str | None; raw campsites.32515.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1368 (str | None; raw campsites.32515.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1369 (str | None; raw campsites.32515.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1370 (str | None; raw campsites.32515.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1371 (str | None; raw campsites.32515.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1372 (str | None; raw campsites.32515.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1373 (str | None; raw campsites.32515.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1374 (str | None; raw campsites.32515.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1375 (str | None; raw campsites.32515.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1376 (str | None; raw campsites.32515.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1377 (str | None; raw campsites.32515.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1378 (str | None; raw campsites.32515.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1379 (str | None; raw campsites.32515.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1380 (str | None; raw campsites.32515.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1381 (str | None; raw campsites.32515.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1382 (str | None; raw campsites.32515.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1383 (str | None; raw campsites.32515.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1384 (str | None; raw campsites.32515.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1385 (str | None; raw campsites.32515.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1386 (str | None; raw campsites.32515.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1387 (str | None; raw campsites.32515.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_315 (int | None; raw campsites.32515.quantities.2026-11-01T00:00:00Z): 1
  campsites_32515_quantities_2026_11_02T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-02T00:00:00Z): 1
  price_316 (int | None; raw campsites.32515.quantities.2026-11-03T00:00:00Z): 1
  count_79 (int | None; raw campsites.32515.quantities.2026-11-04T00:00:00Z): 1
  campsites_32515_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-05T00:00:00Z): 1
  date_1388 (int | None; raw campsites.32515.quantities.2026-11-06T00:00:00Z): 1
  price_317 (int | None; raw campsites.32515.quantities.2026-11-07T00:00:00Z): 1
  campsites_32515_quantities_2026_11_08T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-08T00:00:00Z): 1
  price_318 (int | None; raw campsites.32515.quantities.2026-11-09T00:00:00Z): 1
  price_319 (int | None; raw campsites.32515.quantities.2026-11-10T00:00:00Z): 1
  date_1389 (int | None; raw campsites.32515.quantities.2026-11-11T00:00:00Z): 1
  campsites_32515_quantities_2026_11_12T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-12T00:00:00Z): 1
  price_320 (int | None; raw campsites.32515.quantities.2026-11-13T00:00:00Z): 1
  date_1390 (int | None; raw campsites.32515.quantities.2026-11-14T00:00:00Z): 1
  date_1391 (int | None; raw campsites.32515.quantities.2026-11-15T00:00:00Z): 1
  date_1392 (int | None; raw campsites.32515.quantities.2026-11-16T00:00:00Z): 1
  campsites_32515_quantities_2026_11_17T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-17T00:00:00Z): 1
  campsites_32515_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-18T00:00:00Z): 1
  campsites_32515_quantities_2026_11_19T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-19T00:00:00Z): 1
  date_1393 (int | None; raw campsites.32515.quantities.2026-11-20T00:00:00Z): 1
  campsites_32515_quantities_2026_11_21T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-21T00:00:00Z): 1
  campsites_32515_quantities_2026_11_22T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-22T00:00:00Z): 1
  campsites_32515_quantities_2026_11_23T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-23T00:00:00Z): 1
  date_1394 (int | None; raw campsites.32515.quantities.2026-11-24T00:00:00Z): 1
  date_1395 (int | None; raw campsites.32515.quantities.2026-11-25T00:00:00Z): 1
  count_80 (int | None; raw campsites.32515.quantities.2026-11-26T00:00:00Z): 1
  date_1396 (int | None; raw campsites.32515.quantities.2026-11-27T00:00:00Z): 1
  date_1397 (int | None; raw campsites.32515.quantities.2026-11-28T00:00:00Z): 1
  price_321 (int | None; raw campsites.32515.quantities.2026-11-29T00:00:00Z): 1
  campsites_32515_quantities_2026_11_30T00_00_00Z (int | None; raw campsites.32515.quantities.2026-11-30T00:00:00Z): 1
  campsites_32515_campsite_type (str | None; raw campsites.32515.campsite_type): 'STANDARD ELECTRIC'
  campsites_32515_type_of_use (str | None; raw campsites.32515.type_of_use): 'Overnight'
  campsites_32515_min_num_people (int | None; raw campsites.32515.min_num_people): 1
  campsites_32515_max_num_people (int | None; raw campsites.32515.max_num_people): 8
  rating_31 (str | None; raw campsites.32515.capacity_rating): 'Single'
  campsites_32515_hide_external (bool | None; raw campsites.32515.hide_external): False
  description_12 (None; raw campsites.32515.campsite_rules): None
  campsites_32515_supplemental_camping (None; raw campsites.32515.supplemental_camping): None
  id_48 (str | None; raw campsites.32538.campsite_id): '32538'
  campsites_32538_site (str | None; raw campsites.32538.site): '41'
  campsites_32538_loop (str | None; raw campsites.32538.loop): 'ALPINE RIDGE '
  id_49 (str | None; raw campsites.32538.campsite_reserve_type): 'Site-Specific'
  date_1398 (str | None; raw campsites.32538.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_1399 (str | None; raw campsites.32538.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1400 (str | None; raw campsites.32538.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1401 (str | None; raw campsites.32538.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1402 (str | None; raw campsites.32538.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_1403 (str | None; raw campsites.32538.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1404 (str | None; raw campsites.32538.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1405 (str | None; raw campsites.32538.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1406 (str | None; raw campsites.32538.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1407 (str | None; raw campsites.32538.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1408 (str | None; raw campsites.32538.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1409 (str | None; raw campsites.32538.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1410 (str | None; raw campsites.32538.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1411 (str | None; raw campsites.32538.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1412 (str | None; raw campsites.32538.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1413 (str | None; raw campsites.32538.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1414 (str | None; raw campsites.32538.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1415 (str | None; raw campsites.32538.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1416 (str | None; raw campsites.32538.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1417 (str | None; raw campsites.32538.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_1418 (str | None; raw campsites.32538.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_1419 (str | None; raw campsites.32538.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1420 (str | None; raw campsites.32538.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1421 (str | None; raw campsites.32538.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1422 (str | None; raw campsites.32538.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1423 (str | None; raw campsites.32538.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1424 (str | None; raw campsites.32538.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_1425 (str | None; raw campsites.32538.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_1426 (str | None; raw campsites.32538.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1427 (str | None; raw campsites.32538.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1428 (int | None; raw campsites.32538.quantities.2026-11-01T00:00:00Z): 0
  date_1429 (int | None; raw campsites.32538.quantities.2026-11-02T00:00:00Z): 0
  price_322 (int | None; raw campsites.32538.quantities.2026-11-03T00:00:00Z): 0
  date_1430 (int | None; raw campsites.32538.quantities.2026-11-04T00:00:00Z): 0
  date_1431 (int | None; raw campsites.32538.quantities.2026-11-05T00:00:00Z): 0
  date_1432 (int | None; raw campsites.32538.quantities.2026-11-06T00:00:00Z): 0
  date_1433 (int | None; raw campsites.32538.quantities.2026-11-07T00:00:00Z): 0
  date_1434 (int | None; raw campsites.32538.quantities.2026-11-08T00:00:00Z): 1
  date_1435 (int | None; raw campsites.32538.quantities.2026-11-09T00:00:00Z): 1
  campsites_32538_quantities_2026_11_10T00_00_00Z (int | None; raw campsites.32538.quantities.2026-11-10T00:00:00Z): 1
  price_323 (int | None; raw campsites.32538.quantities.2026-11-11T00:00:00Z): 1
  date_1436 (int | None; raw campsites.32538.quantities.2026-11-12T00:00:00Z): 1
  date_1437 (int | None; raw campsites.32538.quantities.2026-11-13T00:00:00Z): 1
  date_1438 (int | None; raw campsites.32538.quantities.2026-11-14T00:00:00Z): 1
  price_324 (int | None; raw campsites.32538.quantities.2026-11-15T00:00:00Z): 1
  date_1439 (int | None; raw campsites.32538.quantities.2026-11-16T00:00:00Z): 1
  date_1440 (int | None; raw campsites.32538.quantities.2026-11-17T00:00:00Z): 1
  campsites_32538_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32538.quantities.2026-11-18T00:00:00Z): 1
  count_81 (int | None; raw campsites.32538.quantities.2026-11-19T00:00:00Z): 1
  date_1441 (int | None; raw campsites.32538.quantities.2026-11-20T00:00:00Z): 1
  date_1442 (int | None; raw campsites.32538.quantities.2026-11-21T00:00:00Z): 1
  date_1443 (int | None; raw campsites.32538.quantities.2026-11-22T00:00:00Z): 0
  date_1444 (int | None; raw campsites.32538.quantities.2026-11-23T00:00:00Z): 0
  date_1445 (int | None; raw campsites.32538.quantities.2026-11-24T00:00:00Z): 0
  price_325 (int | None; raw campsites.32538.quantities.2026-11-25T00:00:00Z): 0
  date_1446 (int | None; raw campsites.32538.quantities.2026-11-26T00:00:00Z): 0
  price_326 (int | None; raw campsites.32538.quantities.2026-11-27T00:00:00Z): 1
  price_327 (int | None; raw campsites.32538.quantities.2026-11-28T00:00:00Z): 1
  date_1447 (int | None; raw campsites.32538.quantities.2026-11-29T00:00:00Z): 1
  price_328 (int | None; raw campsites.32538.quantities.2026-11-30T00:00:00Z): 1
  campsites_32538_campsite_type (str | None; raw campsites.32538.campsite_type): 'STANDARD ELECTRIC'
  campsites_32538_type_of_use (str | None; raw campsites.32538.type_of_use): 'Overnight'
  campsites_32538_min_num_people (int | None; raw campsites.32538.min_num_people): 1
  campsites_32538_max_num_people (int | None; raw campsites.32538.max_num_people): 8
  rating_32 (str | None; raw campsites.32538.capacity_rating): 'Single'
  campsites_32538_hide_external (bool | None; raw campsites.32538.hide_external): False
  description_13 (None; raw campsites.32538.campsite_rules): None
  campsites_32538_supplemental_camping (None; raw campsites.32538.supplemental_camping): None
  id_50 (str | None; raw campsites.32558.campsite_id): '32558'
  campsites_32558_site (str | None; raw campsites.32558.site): '05'
  campsites_32558_loop (str | None; raw campsites.32558.loop): 'ALPINE RIDGE '
  campsites_32558_campsite_reserve_type (str | None; raw campsites.32558.campsite_reserve_type): 'Site-Specific'
  date_1448 (str | None; raw campsites.32558.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1449 (str | None; raw campsites.32558.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1450 (str | None; raw campsites.32558.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1451 (str | None; raw campsites.32558.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1452 (str | None; raw campsites.32558.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1453 (str | None; raw campsites.32558.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1454 (str | None; raw campsites.32558.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1455 (str | None; raw campsites.32558.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1456 (str | None; raw campsites.32558.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1457 (str | None; raw campsites.32558.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1458 (str | None; raw campsites.32558.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1459 (str | None; raw campsites.32558.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1460 (str | None; raw campsites.32558.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1461 (str | None; raw campsites.32558.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1462 (str | None; raw campsites.32558.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1463 (str | None; raw campsites.32558.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1464 (str | None; raw campsites.32558.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1465 (str | None; raw campsites.32558.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1466 (str | None; raw campsites.32558.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1467 (str | None; raw campsites.32558.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1468 (str | None; raw campsites.32558.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1469 (str | None; raw campsites.32558.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1470 (str | None; raw campsites.32558.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1471 (str | None; raw campsites.32558.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1472 (str | None; raw campsites.32558.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1473 (str | None; raw campsites.32558.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1474 (str | None; raw campsites.32558.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1475 (str | None; raw campsites.32558.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1476 (str | None; raw campsites.32558.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1477 (str | None; raw campsites.32558.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1478 (int | None; raw campsites.32558.quantities.2026-11-01T00:00:00Z): 1
  date_1479 (int | None; raw campsites.32558.quantities.2026-11-02T00:00:00Z): 1
  price_329 (int | None; raw campsites.32558.quantities.2026-11-03T00:00:00Z): 1
  price_330 (int | None; raw campsites.32558.quantities.2026-11-04T00:00:00Z): 1
  price_331 (int | None; raw campsites.32558.quantities.2026-11-05T00:00:00Z): 1
  price_332 (int | None; raw campsites.32558.quantities.2026-11-06T00:00:00Z): 1
  date_1480 (int | None; raw campsites.32558.quantities.2026-11-07T00:00:00Z): 1
  date_1481 (int | None; raw campsites.32558.quantities.2026-11-08T00:00:00Z): 1
  campsites_32558_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32558.quantities.2026-11-09T00:00:00Z): 1
  price_333 (int | None; raw campsites.32558.quantities.2026-11-10T00:00:00Z): 1
  date_1482 (int | None; raw campsites.32558.quantities.2026-11-11T00:00:00Z): 1
  campsites_32558_quantities_2026_11_12T00_00_00Z (int | None; raw campsites.32558.quantities.2026-11-12T00:00:00Z): 1
  date_1483 (int | None; raw campsites.32558.quantities.2026-11-13T00:00:00Z): 1
  date_1484 (int | None; raw campsites.32558.quantities.2026-11-14T00:00:00Z): 1
  price_334 (int | None; raw campsites.32558.quantities.2026-11-15T00:00:00Z): 1
  date_1485 (int | None; raw campsites.32558.quantities.2026-11-16T00:00:00Z): 1
  date_1486 (int | None; raw campsites.32558.quantities.2026-11-17T00:00:00Z): 1
  date_1487 (int | None; raw campsites.32558.quantities.2026-11-18T00:00:00Z): 1
  date_1488 (int | None; raw campsites.32558.quantities.2026-11-19T00:00:00Z): 1
  date_1489 (int | None; raw campsites.32558.quantities.2026-11-20T00:00:00Z): 1
  date_1490 (int | None; raw campsites.32558.quantities.2026-11-21T00:00:00Z): 1
  date_1491 (int | None; raw campsites.32558.quantities.2026-11-22T00:00:00Z): 1
  date_1492 (int | None; raw campsites.32558.quantities.2026-11-23T00:00:00Z): 1
  price_335 (int | None; raw campsites.32558.quantities.2026-11-24T00:00:00Z): 1
  date_1493 (int | None; raw campsites.32558.quantities.2026-11-25T00:00:00Z): 1
  date_1494 (int | None; raw campsites.32558.quantities.2026-11-26T00:00:00Z): 1
  date_1495 (int | None; raw campsites.32558.quantities.2026-11-27T00:00:00Z): 1
  date_1496 (int | None; raw campsites.32558.quantities.2026-11-28T00:00:00Z): 1
  price_336 (int | None; raw campsites.32558.quantities.2026-11-29T00:00:00Z): 1
  date_1497 (int | None; raw campsites.32558.quantities.2026-11-30T00:00:00Z): 1
  campsites_32558_campsite_type (str | None; raw campsites.32558.campsite_type): 'STANDARD ELECTRIC'
  campsites_32558_type_of_use (str | None; raw campsites.32558.type_of_use): 'Overnight'
  campsites_32558_min_num_people (int | None; raw campsites.32558.min_num_people): 1
  campsites_32558_max_num_people (int | None; raw campsites.32558.max_num_people): 8
  rating_33 (str | None; raw campsites.32558.capacity_rating): 'Single'
  campsites_32558_hide_external (bool | None; raw campsites.32558.hide_external): False
  description_14 (None; raw campsites.32558.campsite_rules): None
  campsites_32558_supplemental_camping (None; raw campsites.32558.supplemental_camping): None
  id_51 (str | None; raw campsites.32564.campsite_id): '32564'
  campsites_32564_site (str | None; raw campsites.32564.site): '21'
  campsites_32564_loop (str | None; raw campsites.32564.loop): 'ALPINE RIDGE '
  id_52 (str | None; raw campsites.32564.campsite_reserve_type): 'Site-Specific'
  date_1498 (str | None; raw campsites.32564.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1499 (str | None; raw campsites.32564.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1500 (str | None; raw campsites.32564.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1501 (str | None; raw campsites.32564.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1502 (str | None; raw campsites.32564.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1503 (str | None; raw campsites.32564.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1504 (str | None; raw campsites.32564.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1505 (str | None; raw campsites.32564.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1506 (str | None; raw campsites.32564.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1507 (str | None; raw campsites.32564.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1508 (str | None; raw campsites.32564.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1509 (str | None; raw campsites.32564.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1510 (str | None; raw campsites.32564.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1511 (str | None; raw campsites.32564.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1512 (str | None; raw campsites.32564.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1513 (str | None; raw campsites.32564.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1514 (str | None; raw campsites.32564.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1515 (str | None; raw campsites.32564.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1516 (str | None; raw campsites.32564.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1517 (str | None; raw campsites.32564.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_1518 (str | None; raw campsites.32564.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_1519 (str | None; raw campsites.32564.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1520 (str | None; raw campsites.32564.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_1521 (str | None; raw campsites.32564.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_1522 (str | None; raw campsites.32564.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_1523 (str | None; raw campsites.32564.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_1524 (str | None; raw campsites.32564.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_1525 (str | None; raw campsites.32564.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_1526 (str | None; raw campsites.32564.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1527 (str | None; raw campsites.32564.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1528 (int | None; raw campsites.32564.quantities.2026-11-01T00:00:00Z): 1
  date_1529 (int | None; raw campsites.32564.quantities.2026-11-02T00:00:00Z): 1
  date_1530 (int | None; raw campsites.32564.quantities.2026-11-03T00:00:00Z): 1
  date_1531 (int | None; raw campsites.32564.quantities.2026-11-04T00:00:00Z): 1
  date_1532 (int | None; raw campsites.32564.quantities.2026-11-05T00:00:00Z): 1
  price_337 (int | None; raw campsites.32564.quantities.2026-11-06T00:00:00Z): 1
  date_1533 (int | None; raw campsites.32564.quantities.2026-11-07T00:00:00Z): 1
  date_1534 (int | None; raw campsites.32564.quantities.2026-11-08T00:00:00Z): 1
  price_338 (int | None; raw campsites.32564.quantities.2026-11-09T00:00:00Z): 1
  price_339 (int | None; raw campsites.32564.quantities.2026-11-10T00:00:00Z): 1
  date_1535 (int | None; raw campsites.32564.quantities.2026-11-11T00:00:00Z): 1
  date_1536 (int | None; raw campsites.32564.quantities.2026-11-12T00:00:00Z): 1
  date_1537 (int | None; raw campsites.32564.quantities.2026-11-13T00:00:00Z): 1
  date_1538 (int | None; raw campsites.32564.quantities.2026-11-14T00:00:00Z): 1
  date_1539 (int | None; raw campsites.32564.quantities.2026-11-15T00:00:00Z): 1
  price_340 (int | None; raw campsites.32564.quantities.2026-11-16T00:00:00Z): 1
  date_1540 (int | None; raw campsites.32564.quantities.2026-11-17T00:00:00Z): 1
  date_1541 (int | None; raw campsites.32564.quantities.2026-11-18T00:00:00Z): 1
  date_1542 (int | None; raw campsites.32564.quantities.2026-11-19T00:00:00Z): 1
  count_82 (int | None; raw campsites.32564.quantities.2026-11-20T00:00:00Z): 1
  price_341 (int | None; raw campsites.32564.quantities.2026-11-21T00:00:00Z): 1
  date_1543 (int | None; raw campsites.32564.quantities.2026-11-22T00:00:00Z): 0
  date_1544 (int | None; raw campsites.32564.quantities.2026-11-23T00:00:00Z): 1
  date_1545 (int | None; raw campsites.32564.quantities.2026-11-24T00:00:00Z): 1
  date_1546 (int | None; raw campsites.32564.quantities.2026-11-25T00:00:00Z): 1
  date_1547 (int | None; raw campsites.32564.quantities.2026-11-26T00:00:00Z): 1
  date_1548 (int | None; raw campsites.32564.quantities.2026-11-27T00:00:00Z): 1
  date_1549 (int | None; raw campsites.32564.quantities.2026-11-28T00:00:00Z): 1
  date_1550 (int | None; raw campsites.32564.quantities.2026-11-29T00:00:00Z): 1
  date_1551 (int | None; raw campsites.32564.quantities.2026-11-30T00:00:00Z): 1
  campsites_32564_campsite_type (str | None; raw campsites.32564.campsite_type): 'STANDARD ELECTRIC'
  campsites_32564_type_of_use (str | None; raw campsites.32564.type_of_use): 'Overnight'
  campsites_32564_min_num_people (int | None; raw campsites.32564.min_num_people): 1
  campsites_32564_max_num_people (int | None; raw campsites.32564.max_num_people): 8
  rating_34 (str | None; raw campsites.32564.capacity_rating): 'Single'
  campsites_32564_hide_external (bool | None; raw campsites.32564.hide_external): False
  description_15 (None; raw campsites.32564.campsite_rules): None
  campsites_32564_supplemental_camping (None; raw campsites.32564.supplemental_camping): None
  id_53 (str | None; raw campsites.32565.campsite_id): '32565'
  campsites_32565_site (str | None; raw campsites.32565.site): '34'
  campsites_32565_loop (str | None; raw campsites.32565.loop): 'ALPINE RIDGE '
  campsites_32565_campsite_reserve_type (str | None; raw campsites.32565.campsite_reserve_type): 'Site-Specific'
  date_1552 (str | None; raw campsites.32565.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_1553 (str | None; raw campsites.32565.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1554 (str | None; raw campsites.32565.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1555 (str | None; raw campsites.32565.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1556 (str | None; raw campsites.32565.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_1557 (str | None; raw campsites.32565.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1558 (str | None; raw campsites.32565.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1559 (str | None; raw campsites.32565.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1560 (str | None; raw campsites.32565.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_1561 (str | None; raw campsites.32565.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_1562 (str | None; raw campsites.32565.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_1563 (str | None; raw campsites.32565.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1564 (str | None; raw campsites.32565.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1565 (str | None; raw campsites.32565.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1566 (str | None; raw campsites.32565.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1567 (str | None; raw campsites.32565.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1568 (str | None; raw campsites.32565.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1569 (str | None; raw campsites.32565.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1570 (str | None; raw campsites.32565.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1571 (str | None; raw campsites.32565.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1572 (str | None; raw campsites.32565.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1573 (str | None; raw campsites.32565.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1574 (str | None; raw campsites.32565.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1575 (str | None; raw campsites.32565.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1576 (str | None; raw campsites.32565.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1577 (str | None; raw campsites.32565.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1578 (str | None; raw campsites.32565.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1579 (str | None; raw campsites.32565.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1580 (str | None; raw campsites.32565.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1581 (str | None; raw campsites.32565.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_342 (int | None; raw campsites.32565.quantities.2026-11-01T00:00:00Z): 0
  count_83 (int | None; raw campsites.32565.quantities.2026-11-02T00:00:00Z): 0
  date_1582 (int | None; raw campsites.32565.quantities.2026-11-03T00:00:00Z): 0
  campsites_32565_quantities_2026_11_04T00_00_00Z (int | None; raw campsites.32565.quantities.2026-11-04T00:00:00Z): 0
  campsites_32565_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32565.quantities.2026-11-05T00:00:00Z): 0
  price_343 (int | None; raw campsites.32565.quantities.2026-11-06T00:00:00Z): 0
  price_344 (int | None; raw campsites.32565.quantities.2026-11-07T00:00:00Z): 0
  date_1583 (int | None; raw campsites.32565.quantities.2026-11-08T00:00:00Z): 1
  price_345 (int | None; raw campsites.32565.quantities.2026-11-09T00:00:00Z): 0
  date_1584 (int | None; raw campsites.32565.quantities.2026-11-10T00:00:00Z): 0
  date_1585 (int | None; raw campsites.32565.quantities.2026-11-11T00:00:00Z): 0
  count_84 (int | None; raw campsites.32565.quantities.2026-11-12T00:00:00Z): 0
  date_1586 (int | None; raw campsites.32565.quantities.2026-11-13T00:00:00Z): 0
  price_346 (int | None; raw campsites.32565.quantities.2026-11-14T00:00:00Z): 0
  campsites_32565_quantities_2026_11_15T00_00_00Z (int | None; raw campsites.32565.quantities.2026-11-15T00:00:00Z): 1
  price_347 (int | None; raw campsites.32565.quantities.2026-11-16T00:00:00Z): 1
  date_1587 (int | None; raw campsites.32565.quantities.2026-11-17T00:00:00Z): 1
  date_1588 (int | None; raw campsites.32565.quantities.2026-11-18T00:00:00Z): 1
  date_1589 (int | None; raw campsites.32565.quantities.2026-11-19T00:00:00Z): 1
  price_348 (int | None; raw campsites.32565.quantities.2026-11-20T00:00:00Z): 0
  campsites_32565_quantities_2026_11_21T00_00_00Z (int | None; raw campsites.32565.quantities.2026-11-21T00:00:00Z): 0
  date_1590 (int | None; raw campsites.32565.quantities.2026-11-22T00:00:00Z): 0
  price_349 (int | None; raw campsites.32565.quantities.2026-11-23T00:00:00Z): 0
  price_350 (int | None; raw campsites.32565.quantities.2026-11-24T00:00:00Z): 0
  date_1591 (int | None; raw campsites.32565.quantities.2026-11-25T00:00:00Z): 0
  date_1592 (int | None; raw campsites.32565.quantities.2026-11-26T00:00:00Z): 0
  campsites_32565_quantities_2026_11_27T00_00_00Z (int | None; raw campsites.32565.quantities.2026-11-27T00:00:00Z): 0
  count_85 (int | None; raw campsites.32565.quantities.2026-11-28T00:00:00Z): 0
  price_351 (int | None; raw campsites.32565.quantities.2026-11-29T00:00:00Z): 1
  price_352 (int | None; raw campsites.32565.quantities.2026-11-30T00:00:00Z): 1
  campsites_32565_campsite_type (str | None; raw campsites.32565.campsite_type): 'STANDARD ELECTRIC'
  campsites_32565_type_of_use (str | None; raw campsites.32565.type_of_use): 'Overnight'
  campsites_32565_min_num_people (int | None; raw campsites.32565.min_num_people): 1
  campsites_32565_max_num_people (int | None; raw campsites.32565.max_num_people): 8
  rating_35 (str | None; raw campsites.32565.capacity_rating): 'Single'
  campsites_32565_hide_external (bool | None; raw campsites.32565.hide_external): False
  description_16 (None; raw campsites.32565.campsite_rules): None
  campsites_32565_supplemental_camping (None; raw campsites.32565.supplemental_camping): None
  id_54 (str | None; raw campsites.32635.campsite_id): '32635'
  id_55 (str | None; raw campsites.32635.site): '03'
  campsites_32635_loop (str | None; raw campsites.32635.loop): 'ALPINE RIDGE '
  id_56 (str | None; raw campsites.32635.campsite_reserve_type): 'Site-Specific'
  date_1593 (str | None; raw campsites.32635.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1594 (str | None; raw campsites.32635.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1595 (str | None; raw campsites.32635.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1596 (str | None; raw campsites.32635.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1597 (str | None; raw campsites.32635.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1598 (str | None; raw campsites.32635.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1599 (str | None; raw campsites.32635.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1600 (str | None; raw campsites.32635.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1601 (str | None; raw campsites.32635.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1602 (str | None; raw campsites.32635.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1603 (str | None; raw campsites.32635.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1604 (str | None; raw campsites.32635.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1605 (str | None; raw campsites.32635.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1606 (str | None; raw campsites.32635.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1607 (str | None; raw campsites.32635.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1608 (str | None; raw campsites.32635.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1609 (str | None; raw campsites.32635.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1610 (str | None; raw campsites.32635.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1611 (str | None; raw campsites.32635.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1612 (str | None; raw campsites.32635.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1613 (str | None; raw campsites.32635.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1614 (str | None; raw campsites.32635.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1615 (str | None; raw campsites.32635.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1616 (str | None; raw campsites.32635.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1617 (str | None; raw campsites.32635.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1618 (str | None; raw campsites.32635.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1619 (str | None; raw campsites.32635.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1620 (str | None; raw campsites.32635.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1621 (str | None; raw campsites.32635.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1622 (str | None; raw campsites.32635.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_353 (int | None; raw campsites.32635.quantities.2026-11-01T00:00:00Z): 1
  date_1623 (int | None; raw campsites.32635.quantities.2026-11-02T00:00:00Z): 1
  price_354 (int | None; raw campsites.32635.quantities.2026-11-03T00:00:00Z): 1
  price_355 (int | None; raw campsites.32635.quantities.2026-11-04T00:00:00Z): 1
  count_86 (int | None; raw campsites.32635.quantities.2026-11-05T00:00:00Z): 1
  price_356 (int | None; raw campsites.32635.quantities.2026-11-06T00:00:00Z): 1
  price_357 (int | None; raw campsites.32635.quantities.2026-11-07T00:00:00Z): 1
  date_1624 (int | None; raw campsites.32635.quantities.2026-11-08T00:00:00Z): 1
  price_358 (int | None; raw campsites.32635.quantities.2026-11-09T00:00:00Z): 1
  price_359 (int | None; raw campsites.32635.quantities.2026-11-10T00:00:00Z): 1
  price_360 (int | None; raw campsites.32635.quantities.2026-11-11T00:00:00Z): 1
  price_361 (int | None; raw campsites.32635.quantities.2026-11-12T00:00:00Z): 1
  date_1625 (int | None; raw campsites.32635.quantities.2026-11-13T00:00:00Z): 1
  price_362 (int | None; raw campsites.32635.quantities.2026-11-14T00:00:00Z): 1
  campsites_32635_quantities_2026_11_15T00_00_00Z (int | None; raw campsites.32635.quantities.2026-11-15T00:00:00Z): 1
  date_1626 (int | None; raw campsites.32635.quantities.2026-11-16T00:00:00Z): 1
  price_363 (int | None; raw campsites.32635.quantities.2026-11-17T00:00:00Z): 1
  price_364 (int | None; raw campsites.32635.quantities.2026-11-18T00:00:00Z): 1
  price_365 (int | None; raw campsites.32635.quantities.2026-11-19T00:00:00Z): 1
  price_366 (int | None; raw campsites.32635.quantities.2026-11-20T00:00:00Z): 1
  price_367 (int | None; raw campsites.32635.quantities.2026-11-21T00:00:00Z): 1
  price_368 (int | None; raw campsites.32635.quantities.2026-11-22T00:00:00Z): 1
  date_1627 (int | None; raw campsites.32635.quantities.2026-11-23T00:00:00Z): 1
  date_1628 (int | None; raw campsites.32635.quantities.2026-11-24T00:00:00Z): 1
  date_1629 (int | None; raw campsites.32635.quantities.2026-11-25T00:00:00Z): 1
  date_1630 (int | None; raw campsites.32635.quantities.2026-11-26T00:00:00Z): 1
  price_369 (int | None; raw campsites.32635.quantities.2026-11-27T00:00:00Z): 1
  date_1631 (int | None; raw campsites.32635.quantities.2026-11-28T00:00:00Z): 1
  price_370 (int | None; raw campsites.32635.quantities.2026-11-29T00:00:00Z): 1
  price_371 (int | None; raw campsites.32635.quantities.2026-11-30T00:00:00Z): 1
  campsites_32635_campsite_type (str | None; raw campsites.32635.campsite_type): 'STANDARD ELECTRIC'
  campsites_32635_type_of_use (str | None; raw campsites.32635.type_of_use): 'Overnight'
  campsites_32635_min_num_people (int | None; raw campsites.32635.min_num_people): 1
  campsites_32635_max_num_people (int | None; raw campsites.32635.max_num_people): 8
  rating_36 (str | None; raw campsites.32635.capacity_rating): 'Single'
  campsites_32635_hide_external (bool | None; raw campsites.32635.hide_external): False
  description_17 (None; raw campsites.32635.campsite_rules): None
  campsites_32635_supplemental_camping (None; raw campsites.32635.supplemental_camping): None
  id_57 (str | None; raw campsites.32740.campsite_id): '32740'
  id_58 (str | None; raw campsites.32740.site): '22'
  campsites_32740_loop (str | None; raw campsites.32740.loop): 'ALPINE RIDGE '
  id_59 (str | None; raw campsites.32740.campsite_reserve_type): 'Site-Specific'
  date_1632 (str | None; raw campsites.32740.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1633 (str | None; raw campsites.32740.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1634 (str | None; raw campsites.32740.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1635 (str | None; raw campsites.32740.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1636 (str | None; raw campsites.32740.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1637 (str | None; raw campsites.32740.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_1638 (str | None; raw campsites.32740.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_1639 (str | None; raw campsites.32740.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_1640 (str | None; raw campsites.32740.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_1641 (str | None; raw campsites.32740.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_1642 (str | None; raw campsites.32740.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_1643 (str | None; raw campsites.32740.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_1644 (str | None; raw campsites.32740.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_1645 (str | None; raw campsites.32740.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_1646 (str | None; raw campsites.32740.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1647 (str | None; raw campsites.32740.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1648 (str | None; raw campsites.32740.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1649 (str | None; raw campsites.32740.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1650 (str | None; raw campsites.32740.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1651 (str | None; raw campsites.32740.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_1652 (str | None; raw campsites.32740.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_1653 (str | None; raw campsites.32740.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1654 (str | None; raw campsites.32740.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_1655 (str | None; raw campsites.32740.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_1656 (str | None; raw campsites.32740.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1657 (str | None; raw campsites.32740.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1658 (str | None; raw campsites.32740.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1659 (str | None; raw campsites.32740.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1660 (str | None; raw campsites.32740.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1661 (str | None; raw campsites.32740.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1662 (int | None; raw campsites.32740.quantities.2026-11-01T00:00:00Z): 1
  date_1663 (int | None; raw campsites.32740.quantities.2026-11-02T00:00:00Z): 1
  date_1664 (int | None; raw campsites.32740.quantities.2026-11-03T00:00:00Z): 1
  date_1665 (int | None; raw campsites.32740.quantities.2026-11-04T00:00:00Z): 1
  date_1666 (int | None; raw campsites.32740.quantities.2026-11-05T00:00:00Z): 1
  date_1667 (int | None; raw campsites.32740.quantities.2026-11-06T00:00:00Z): 1
  date_1668 (int | None; raw campsites.32740.quantities.2026-11-07T00:00:00Z): 1
  date_1669 (int | None; raw campsites.32740.quantities.2026-11-08T00:00:00Z): 1
  date_1670 (int | None; raw campsites.32740.quantities.2026-11-09T00:00:00Z): 1
  date_1671 (int | None; raw campsites.32740.quantities.2026-11-10T00:00:00Z): 1
  date_1672 (int | None; raw campsites.32740.quantities.2026-11-11T00:00:00Z): 1
  date_1673 (int | None; raw campsites.32740.quantities.2026-11-12T00:00:00Z): 1
  date_1674 (int | None; raw campsites.32740.quantities.2026-11-13T00:00:00Z): 1
  price_372 (int | None; raw campsites.32740.quantities.2026-11-14T00:00:00Z): 1
  date_1675 (int | None; raw campsites.32740.quantities.2026-11-15T00:00:00Z): 1
  date_1676 (int | None; raw campsites.32740.quantities.2026-11-16T00:00:00Z): 1
  date_1677 (int | None; raw campsites.32740.quantities.2026-11-17T00:00:00Z): 1
  date_1678 (int | None; raw campsites.32740.quantities.2026-11-18T00:00:00Z): 1
  date_1679 (int | None; raw campsites.32740.quantities.2026-11-19T00:00:00Z): 1
  date_1680 (int | None; raw campsites.32740.quantities.2026-11-20T00:00:00Z): 1
  date_1681 (int | None; raw campsites.32740.quantities.2026-11-21T00:00:00Z): 1
  date_1682 (int | None; raw campsites.32740.quantities.2026-11-22T00:00:00Z): 0
  date_1683 (int | None; raw campsites.32740.quantities.2026-11-23T00:00:00Z): 1
  date_1684 (int | None; raw campsites.32740.quantities.2026-11-24T00:00:00Z): 1
  price_373 (int | None; raw campsites.32740.quantities.2026-11-25T00:00:00Z): 0
  date_1685 (int | None; raw campsites.32740.quantities.2026-11-26T00:00:00Z): 0
  date_1686 (int | None; raw campsites.32740.quantities.2026-11-27T00:00:00Z): 0
  date_1687 (int | None; raw campsites.32740.quantities.2026-11-28T00:00:00Z): 0
  date_1688 (int | None; raw campsites.32740.quantities.2026-11-29T00:00:00Z): 1
  date_1689 (int | None; raw campsites.32740.quantities.2026-11-30T00:00:00Z): 1
  campsites_32740_campsite_type (str | None; raw campsites.32740.campsite_type): 'STANDARD ELECTRIC'
  campsites_32740_type_of_use (str | None; raw campsites.32740.type_of_use): 'Overnight'
  campsites_32740_min_num_people (int | None; raw campsites.32740.min_num_people): 1
  campsites_32740_max_num_people (int | None; raw campsites.32740.max_num_people): 8
  rating_37 (str | None; raw campsites.32740.capacity_rating): 'Single'
  campsites_32740_hide_external (bool | None; raw campsites.32740.hide_external): False
  campsites_32740_campsite_rules (None; raw campsites.32740.campsite_rules): None
  campsites_32740_supplemental_camping (None; raw campsites.32740.supplemental_camping): None
  id_60 (str | None; raw campsites.32745.campsite_id): '32745'
  campsites_32745_site (str | None; raw campsites.32745.site): '06'
  campsites_32745_loop (str | None; raw campsites.32745.loop): 'ALPINE RIDGE '
  id_61 (str | None; raw campsites.32745.campsite_reserve_type): 'Site-Specific'
  date_1690 (str | None; raw campsites.32745.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1691 (str | None; raw campsites.32745.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1692 (str | None; raw campsites.32745.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1693 (str | None; raw campsites.32745.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1694 (str | None; raw campsites.32745.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1695 (str | None; raw campsites.32745.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1696 (str | None; raw campsites.32745.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1697 (str | None; raw campsites.32745.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1698 (str | None; raw campsites.32745.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1699 (str | None; raw campsites.32745.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1700 (str | None; raw campsites.32745.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1701 (str | None; raw campsites.32745.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1702 (str | None; raw campsites.32745.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1703 (str | None; raw campsites.32745.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1704 (str | None; raw campsites.32745.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1705 (str | None; raw campsites.32745.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1706 (str | None; raw campsites.32745.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1707 (str | None; raw campsites.32745.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1708 (str | None; raw campsites.32745.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1709 (str | None; raw campsites.32745.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1710 (str | None; raw campsites.32745.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1711 (str | None; raw campsites.32745.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1712 (str | None; raw campsites.32745.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1713 (str | None; raw campsites.32745.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1714 (str | None; raw campsites.32745.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1715 (str | None; raw campsites.32745.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1716 (str | None; raw campsites.32745.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1717 (str | None; raw campsites.32745.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1718 (str | None; raw campsites.32745.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1719 (str | None; raw campsites.32745.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_374 (int | None; raw campsites.32745.quantities.2026-11-01T00:00:00Z): 1
  date_1720 (int | None; raw campsites.32745.quantities.2026-11-02T00:00:00Z): 1
  date_1721 (int | None; raw campsites.32745.quantities.2026-11-03T00:00:00Z): 1
  price_375 (int | None; raw campsites.32745.quantities.2026-11-04T00:00:00Z): 1
  price_376 (int | None; raw campsites.32745.quantities.2026-11-05T00:00:00Z): 1
  date_1722 (int | None; raw campsites.32745.quantities.2026-11-06T00:00:00Z): 1
  date_1723 (int | None; raw campsites.32745.quantities.2026-11-07T00:00:00Z): 1
  price_377 (int | None; raw campsites.32745.quantities.2026-11-08T00:00:00Z): 1
  date_1724 (int | None; raw campsites.32745.quantities.2026-11-09T00:00:00Z): 1
  date_1725 (int | None; raw campsites.32745.quantities.2026-11-10T00:00:00Z): 1
  price_378 (int | None; raw campsites.32745.quantities.2026-11-11T00:00:00Z): 1
  date_1726 (int | None; raw campsites.32745.quantities.2026-11-12T00:00:00Z): 1
  price_379 (int | None; raw campsites.32745.quantities.2026-11-13T00:00:00Z): 1
  price_380 (int | None; raw campsites.32745.quantities.2026-11-14T00:00:00Z): 1
  price_381 (int | None; raw campsites.32745.quantities.2026-11-15T00:00:00Z): 1
  price_382 (int | None; raw campsites.32745.quantities.2026-11-16T00:00:00Z): 1
  price_383 (int | None; raw campsites.32745.quantities.2026-11-17T00:00:00Z): 1
  price_384 (int | None; raw campsites.32745.quantities.2026-11-18T00:00:00Z): 1
  price_385 (int | None; raw campsites.32745.quantities.2026-11-19T00:00:00Z): 1
  date_1727 (int | None; raw campsites.32745.quantities.2026-11-20T00:00:00Z): 1
  price_386 (int | None; raw campsites.32745.quantities.2026-11-21T00:00:00Z): 1
  count_87 (int | None; raw campsites.32745.quantities.2026-11-22T00:00:00Z): 1
  date_1728 (int | None; raw campsites.32745.quantities.2026-11-23T00:00:00Z): 1
  price_387 (int | None; raw campsites.32745.quantities.2026-11-24T00:00:00Z): 1
  price_388 (int | None; raw campsites.32745.quantities.2026-11-25T00:00:00Z): 1
  count_88 (int | None; raw campsites.32745.quantities.2026-11-26T00:00:00Z): 1
  price_389 (int | None; raw campsites.32745.quantities.2026-11-27T00:00:00Z): 1
  price_390 (int | None; raw campsites.32745.quantities.2026-11-28T00:00:00Z): 1
  date_1729 (int | None; raw campsites.32745.quantities.2026-11-29T00:00:00Z): 1
  price_391 (int | None; raw campsites.32745.quantities.2026-11-30T00:00:00Z): 1
  campsites_32745_campsite_type (str | None; raw campsites.32745.campsite_type): 'STANDARD ELECTRIC'
  campsites_32745_type_of_use (str | None; raw campsites.32745.type_of_use): 'Overnight'
  campsites_32745_min_num_people (int | None; raw campsites.32745.min_num_people): 1
  campsites_32745_max_num_people (int | None; raw campsites.32745.max_num_people): 8
  rating_38 (str | None; raw campsites.32745.capacity_rating): 'Single'
  campsites_32745_hide_external (bool | None; raw campsites.32745.hide_external): False
  description_18 (None; raw campsites.32745.campsite_rules): None
  campsites_32745_supplemental_camping (None; raw campsites.32745.supplemental_camping): None
  id_62 (str | None; raw campsites.32775.campsite_id): '32775'
  id_63 (str | None; raw campsites.32775.site): '30'
  campsites_32775_loop (str | None; raw campsites.32775.loop): 'ALPINE RIDGE '
  campsites_32775_campsite_reserve_type (str | None; raw campsites.32775.campsite_reserve_type): 'Site-Specific'
  date_1730 (str | None; raw campsites.32775.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_1731 (str | None; raw campsites.32775.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1732 (str | None; raw campsites.32775.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1733 (str | None; raw campsites.32775.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1734 (str | None; raw campsites.32775.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_1735 (str | None; raw campsites.32775.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1736 (str | None; raw campsites.32775.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1737 (str | None; raw campsites.32775.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_1738 (str | None; raw campsites.32775.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_1739 (str | None; raw campsites.32775.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_1740 (str | None; raw campsites.32775.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_1741 (str | None; raw campsites.32775.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1742 (str | None; raw campsites.32775.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1743 (str | None; raw campsites.32775.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1744 (str | None; raw campsites.32775.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_1745 (str | None; raw campsites.32775.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_1746 (str | None; raw campsites.32775.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_1747 (str | None; raw campsites.32775.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_1748 (str | None; raw campsites.32775.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_1749 (str | None; raw campsites.32775.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1750 (str | None; raw campsites.32775.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1751 (str | None; raw campsites.32775.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1752 (str | None; raw campsites.32775.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1753 (str | None; raw campsites.32775.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1754 (str | None; raw campsites.32775.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1755 (str | None; raw campsites.32775.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1756 (str | None; raw campsites.32775.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1757 (str | None; raw campsites.32775.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1758 (str | None; raw campsites.32775.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1759 (str | None; raw campsites.32775.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_392 (int | None; raw campsites.32775.quantities.2026-11-01T00:00:00Z): 0
  date_1760 (int | None; raw campsites.32775.quantities.2026-11-02T00:00:00Z): 0
  price_393 (int | None; raw campsites.32775.quantities.2026-11-03T00:00:00Z): 0
  date_1761 (int | None; raw campsites.32775.quantities.2026-11-04T00:00:00Z): 0
  campsites_32775_quantities_2026_11_05T00_00_00Z (int | None; raw campsites.32775.quantities.2026-11-05T00:00:00Z): 0
  date_1762 (int | None; raw campsites.32775.quantities.2026-11-06T00:00:00Z): 0
  price_394 (int | None; raw campsites.32775.quantities.2026-11-07T00:00:00Z): 0
  price_395 (int | None; raw campsites.32775.quantities.2026-11-08T00:00:00Z): 0
  date_1763 (int | None; raw campsites.32775.quantities.2026-11-09T00:00:00Z): 0
  price_396 (int | None; raw campsites.32775.quantities.2026-11-10T00:00:00Z): 0
  price_397 (int | None; raw campsites.32775.quantities.2026-11-11T00:00:00Z): 0
  price_398 (int | None; raw campsites.32775.quantities.2026-11-12T00:00:00Z): 0
  date_1764 (int | None; raw campsites.32775.quantities.2026-11-13T00:00:00Z): 0
  date_1765 (int | None; raw campsites.32775.quantities.2026-11-14T00:00:00Z): 0
  date_1766 (int | None; raw campsites.32775.quantities.2026-11-15T00:00:00Z): 0
  price_399 (int | None; raw campsites.32775.quantities.2026-11-16T00:00:00Z): 0
  price_400 (int | None; raw campsites.32775.quantities.2026-11-17T00:00:00Z): 0
  price_401 (int | None; raw campsites.32775.quantities.2026-11-18T00:00:00Z): 0
  date_1767 (int | None; raw campsites.32775.quantities.2026-11-19T00:00:00Z): 0
  date_1768 (int | None; raw campsites.32775.quantities.2026-11-20T00:00:00Z): 0
  date_1769 (int | None; raw campsites.32775.quantities.2026-11-21T00:00:00Z): 0
  date_1770 (int | None; raw campsites.32775.quantities.2026-11-22T00:00:00Z): 0
  date_1771 (int | None; raw campsites.32775.quantities.2026-11-23T00:00:00Z): 0
  price_402 (int | None; raw campsites.32775.quantities.2026-11-24T00:00:00Z): 0
  price_403 (int | None; raw campsites.32775.quantities.2026-11-25T00:00:00Z): 0
  price_404 (int | None; raw campsites.32775.quantities.2026-11-26T00:00:00Z): 0
  date_1772 (int | None; raw campsites.32775.quantities.2026-11-27T00:00:00Z): 0
  date_1773 (int | None; raw campsites.32775.quantities.2026-11-28T00:00:00Z): 0
  date_1774 (int | None; raw campsites.32775.quantities.2026-11-29T00:00:00Z): 1
  price_405 (int | None; raw campsites.32775.quantities.2026-11-30T00:00:00Z): 1
  campsites_32775_campsite_type (str | None; raw campsites.32775.campsite_type): 'STANDARD ELECTRIC'
  campsites_32775_type_of_use (str | None; raw campsites.32775.type_of_use): 'Overnight'
  campsites_32775_min_num_people (int | None; raw campsites.32775.min_num_people): 1
  campsites_32775_max_num_people (int | None; raw campsites.32775.max_num_people): 8
  rating_39 (str | None; raw campsites.32775.capacity_rating): 'Single'
  campsites_32775_hide_external (bool | None; raw campsites.32775.hide_external): False
  description_19 (None; raw campsites.32775.campsite_rules): None
  campsites_32775_supplemental_camping (None; raw campsites.32775.supplemental_camping): None
  id_64 (str | None; raw campsites.32777.campsite_id): '32777'
  id_65 (str | None; raw campsites.32777.site): '13'
  campsites_32777_loop (str | None; raw campsites.32777.loop): 'ALPINE RIDGE '
  id_66 (str | None; raw campsites.32777.campsite_reserve_type): 'Site-Specific'
  date_1775 (str | None; raw campsites.32777.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1776 (str | None; raw campsites.32777.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1777 (str | None; raw campsites.32777.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1778 (str | None; raw campsites.32777.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1779 (str | None; raw campsites.32777.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1780 (str | None; raw campsites.32777.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1781 (str | None; raw campsites.32777.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1782 (str | None; raw campsites.32777.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1783 (str | None; raw campsites.32777.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1784 (str | None; raw campsites.32777.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1785 (str | None; raw campsites.32777.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1786 (str | None; raw campsites.32777.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1787 (str | None; raw campsites.32777.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1788 (str | None; raw campsites.32777.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1789 (str | None; raw campsites.32777.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1790 (str | None; raw campsites.32777.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1791 (str | None; raw campsites.32777.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1792 (str | None; raw campsites.32777.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1793 (str | None; raw campsites.32777.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1794 (str | None; raw campsites.32777.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1795 (str | None; raw campsites.32777.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1796 (str | None; raw campsites.32777.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1797 (str | None; raw campsites.32777.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1798 (str | None; raw campsites.32777.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1799 (str | None; raw campsites.32777.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1800 (str | None; raw campsites.32777.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1801 (str | None; raw campsites.32777.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1802 (str | None; raw campsites.32777.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1803 (str | None; raw campsites.32777.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1804 (str | None; raw campsites.32777.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_406 (int | None; raw campsites.32777.quantities.2026-11-01T00:00:00Z): 1
  date_1805 (int | None; raw campsites.32777.quantities.2026-11-02T00:00:00Z): 1
  price_407 (int | None; raw campsites.32777.quantities.2026-11-03T00:00:00Z): 1
  date_1806 (int | None; raw campsites.32777.quantities.2026-11-04T00:00:00Z): 1
  price_408 (int | None; raw campsites.32777.quantities.2026-11-05T00:00:00Z): 1
  date_1807 (int | None; raw campsites.32777.quantities.2026-11-06T00:00:00Z): 1
  date_1808 (int | None; raw campsites.32777.quantities.2026-11-07T00:00:00Z): 1
  price_409 (int | None; raw campsites.32777.quantities.2026-11-08T00:00:00Z): 1
  price_410 (int | None; raw campsites.32777.quantities.2026-11-09T00:00:00Z): 1
  date_1809 (int | None; raw campsites.32777.quantities.2026-11-10T00:00:00Z): 1
  price_411 (int | None; raw campsites.32777.quantities.2026-11-11T00:00:00Z): 1
  date_1810 (int | None; raw campsites.32777.quantities.2026-11-12T00:00:00Z): 1
  price_412 (int | None; raw campsites.32777.quantities.2026-11-13T00:00:00Z): 1
  date_1811 (int | None; raw campsites.32777.quantities.2026-11-14T00:00:00Z): 1
  price_413 (int | None; raw campsites.32777.quantities.2026-11-15T00:00:00Z): 1
  date_1812 (int | None; raw campsites.32777.quantities.2026-11-16T00:00:00Z): 1
  date_1813 (int | None; raw campsites.32777.quantities.2026-11-17T00:00:00Z): 1
  date_1814 (int | None; raw campsites.32777.quantities.2026-11-18T00:00:00Z): 1
  date_1815 (int | None; raw campsites.32777.quantities.2026-11-19T00:00:00Z): 1
  price_414 (int | None; raw campsites.32777.quantities.2026-11-20T00:00:00Z): 1
  price_415 (int | None; raw campsites.32777.quantities.2026-11-21T00:00:00Z): 1
  date_1816 (int | None; raw campsites.32777.quantities.2026-11-22T00:00:00Z): 1
  date_1817 (int | None; raw campsites.32777.quantities.2026-11-23T00:00:00Z): 1
  price_416 (int | None; raw campsites.32777.quantities.2026-11-24T00:00:00Z): 1
  price_417 (int | None; raw campsites.32777.quantities.2026-11-25T00:00:00Z): 1
  price_418 (int | None; raw campsites.32777.quantities.2026-11-26T00:00:00Z): 1
  date_1818 (int | None; raw campsites.32777.quantities.2026-11-27T00:00:00Z): 1
  price_419 (int | None; raw campsites.32777.quantities.2026-11-28T00:00:00Z): 1
  date_1819 (int | None; raw campsites.32777.quantities.2026-11-29T00:00:00Z): 1
  price_420 (int | None; raw campsites.32777.quantities.2026-11-30T00:00:00Z): 1
  campsites_32777_campsite_type (str | None; raw campsites.32777.campsite_type): 'STANDARD ELECTRIC'
  campsites_32777_type_of_use (str | None; raw campsites.32777.type_of_use): 'Overnight'
  campsites_32777_min_num_people (int | None; raw campsites.32777.min_num_people): 1
  campsites_32777_max_num_people (int | None; raw campsites.32777.max_num_people): 8
  rating_40 (str | None; raw campsites.32777.capacity_rating): 'Single'
  campsites_32777_hide_external (bool | None; raw campsites.32777.hide_external): False
  description_20 (None; raw campsites.32777.campsite_rules): None
  campsites_32777_supplemental_camping (None; raw campsites.32777.supplemental_camping): None
  id_67 (str | None; raw campsites.32785.campsite_id): '32785'
  campsites_32785_site (str | None; raw campsites.32785.site): '27'
  campsites_32785_loop (str | None; raw campsites.32785.loop): 'ALPINE RIDGE '
  campsites_32785_campsite_reserve_type (str | None; raw campsites.32785.campsite_reserve_type): 'Site-Specific'
  date_1820 (str | None; raw campsites.32785.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_1821 (str | None; raw campsites.32785.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1822 (str | None; raw campsites.32785.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1823 (str | None; raw campsites.32785.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1824 (str | None; raw campsites.32785.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_1825 (str | None; raw campsites.32785.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1826 (str | None; raw campsites.32785.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1827 (str | None; raw campsites.32785.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_1828 (str | None; raw campsites.32785.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_1829 (str | None; raw campsites.32785.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_1830 (str | None; raw campsites.32785.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_1831 (str | None; raw campsites.32785.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1832 (str | None; raw campsites.32785.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1833 (str | None; raw campsites.32785.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1834 (str | None; raw campsites.32785.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_1835 (str | None; raw campsites.32785.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_1836 (str | None; raw campsites.32785.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_1837 (str | None; raw campsites.32785.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_1838 (str | None; raw campsites.32785.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_1839 (str | None; raw campsites.32785.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_1840 (str | None; raw campsites.32785.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_1841 (str | None; raw campsites.32785.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_1842 (str | None; raw campsites.32785.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_1843 (str | None; raw campsites.32785.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_1844 (str | None; raw campsites.32785.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_1845 (str | None; raw campsites.32785.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_1846 (str | None; raw campsites.32785.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_1847 (str | None; raw campsites.32785.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_1848 (str | None; raw campsites.32785.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1849 (str | None; raw campsites.32785.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_421 (int | None; raw campsites.32785.quantities.2026-11-01T00:00:00Z): 0
  price_422 (int | None; raw campsites.32785.quantities.2026-11-02T00:00:00Z): 0
  date_1850 (int | None; raw campsites.32785.quantities.2026-11-03T00:00:00Z): 0
  date_1851 (int | None; raw campsites.32785.quantities.2026-11-04T00:00:00Z): 0
  date_1852 (int | None; raw campsites.32785.quantities.2026-11-05T00:00:00Z): 0
  price_423 (int | None; raw campsites.32785.quantities.2026-11-06T00:00:00Z): 0
  price_424 (int | None; raw campsites.32785.quantities.2026-11-07T00:00:00Z): 0
  date_1853 (int | None; raw campsites.32785.quantities.2026-11-08T00:00:00Z): 0
  date_1854 (int | None; raw campsites.32785.quantities.2026-11-09T00:00:00Z): 0
  price_425 (int | None; raw campsites.32785.quantities.2026-11-10T00:00:00Z): 0
  date_1855 (int | None; raw campsites.32785.quantities.2026-11-11T00:00:00Z): 0
  date_1856 (int | None; raw campsites.32785.quantities.2026-11-12T00:00:00Z): 0
  date_1857 (int | None; raw campsites.32785.quantities.2026-11-13T00:00:00Z): 0
  price_426 (int | None; raw campsites.32785.quantities.2026-11-14T00:00:00Z): 0
  price_427 (int | None; raw campsites.32785.quantities.2026-11-15T00:00:00Z): 0
  date_1858 (int | None; raw campsites.32785.quantities.2026-11-16T00:00:00Z): 0
  price_428 (int | None; raw campsites.32785.quantities.2026-11-17T00:00:00Z): 0
  price_429 (int | None; raw campsites.32785.quantities.2026-11-18T00:00:00Z): 0
  price_430 (int | None; raw campsites.32785.quantities.2026-11-19T00:00:00Z): 0
  price_431 (int | None; raw campsites.32785.quantities.2026-11-20T00:00:00Z): 0
  price_432 (int | None; raw campsites.32785.quantities.2026-11-21T00:00:00Z): 0
  price_433 (int | None; raw campsites.32785.quantities.2026-11-22T00:00:00Z): 0
  date_1859 (int | None; raw campsites.32785.quantities.2026-11-23T00:00:00Z): 0
  campsites_32785_quantities_2026_11_24T00_00_00Z (int | None; raw campsites.32785.quantities.2026-11-24T00:00:00Z): 0
  price_434 (int | None; raw campsites.32785.quantities.2026-11-25T00:00:00Z): 1
  price_435 (int | None; raw campsites.32785.quantities.2026-11-26T00:00:00Z): 1
  date_1860 (int | None; raw campsites.32785.quantities.2026-11-27T00:00:00Z): 1
  date_1861 (int | None; raw campsites.32785.quantities.2026-11-28T00:00:00Z): 1
  price_436 (int | None; raw campsites.32785.quantities.2026-11-29T00:00:00Z): 1
  price_437 (int | None; raw campsites.32785.quantities.2026-11-30T00:00:00Z): 1
  campsites_32785_campsite_type (str | None; raw campsites.32785.campsite_type): 'STANDARD ELECTRIC'
  campsites_32785_type_of_use (str | None; raw campsites.32785.type_of_use): 'Overnight'
  campsites_32785_min_num_people (int | None; raw campsites.32785.min_num_people): 1
  campsites_32785_max_num_people (int | None; raw campsites.32785.max_num_people): 8
  rating_41 (str | None; raw campsites.32785.capacity_rating): 'Single'
  campsites_32785_hide_external (bool | None; raw campsites.32785.hide_external): False
  description_21 (None; raw campsites.32785.campsite_rules): None
  campsites_32785_supplemental_camping (None; raw campsites.32785.supplemental_camping): None
  id_68 (str | None; raw campsites.32804.campsite_id): '32804'
  campsites_32804_site (str | None; raw campsites.32804.site): '40'
  campsites_32804_loop (str | None; raw campsites.32804.loop): 'ALPINE RIDGE '
  campsites_32804_campsite_reserve_type (str | None; raw campsites.32804.campsite_reserve_type): 'Site-Specific'
  date_1862 (str | None; raw campsites.32804.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_1863 (str | None; raw campsites.32804.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_1864 (str | None; raw campsites.32804.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_1865 (str | None; raw campsites.32804.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_1866 (str | None; raw campsites.32804.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_1867 (str | None; raw campsites.32804.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1868 (str | None; raw campsites.32804.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1869 (str | None; raw campsites.32804.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_1870 (str | None; raw campsites.32804.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_1871 (str | None; raw campsites.32804.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_1872 (str | None; raw campsites.32804.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_1873 (str | None; raw campsites.32804.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1874 (str | None; raw campsites.32804.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1875 (str | None; raw campsites.32804.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1876 (str | None; raw campsites.32804.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_1877 (str | None; raw campsites.32804.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_1878 (str | None; raw campsites.32804.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_1879 (str | None; raw campsites.32804.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_1880 (str | None; raw campsites.32804.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_1881 (str | None; raw campsites.32804.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_1882 (str | None; raw campsites.32804.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_1883 (str | None; raw campsites.32804.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_1884 (str | None; raw campsites.32804.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_1885 (str | None; raw campsites.32804.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_1886 (str | None; raw campsites.32804.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_1887 (str | None; raw campsites.32804.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_1888 (str | None; raw campsites.32804.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_1889 (str | None; raw campsites.32804.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_1890 (str | None; raw campsites.32804.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1891 (str | None; raw campsites.32804.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_1892 (int | None; raw campsites.32804.quantities.2026-11-01T00:00:00Z): 0
  date_1893 (int | None; raw campsites.32804.quantities.2026-11-02T00:00:00Z): 0
  date_1894 (int | None; raw campsites.32804.quantities.2026-11-03T00:00:00Z): 0
  date_1895 (int | None; raw campsites.32804.quantities.2026-11-04T00:00:00Z): 0
  date_1896 (int | None; raw campsites.32804.quantities.2026-11-05T00:00:00Z): 0
  price_438 (int | None; raw campsites.32804.quantities.2026-11-06T00:00:00Z): 0
  price_439 (int | None; raw campsites.32804.quantities.2026-11-07T00:00:00Z): 0
  date_1897 (int | None; raw campsites.32804.quantities.2026-11-08T00:00:00Z): 0
  price_440 (int | None; raw campsites.32804.quantities.2026-11-09T00:00:00Z): 0
  date_1898 (int | None; raw campsites.32804.quantities.2026-11-10T00:00:00Z): 0
  date_1899 (int | None; raw campsites.32804.quantities.2026-11-11T00:00:00Z): 0
  date_1900 (int | None; raw campsites.32804.quantities.2026-11-12T00:00:00Z): 0
  price_441 (int | None; raw campsites.32804.quantities.2026-11-13T00:00:00Z): 0
  date_1901 (int | None; raw campsites.32804.quantities.2026-11-14T00:00:00Z): 0
  price_442 (int | None; raw campsites.32804.quantities.2026-11-15T00:00:00Z): 1
  price_443 (int | None; raw campsites.32804.quantities.2026-11-16T00:00:00Z): 1
  date_1902 (int | None; raw campsites.32804.quantities.2026-11-17T00:00:00Z): 1
  date_1903 (int | None; raw campsites.32804.quantities.2026-11-18T00:00:00Z): 1
  date_1904 (int | None; raw campsites.32804.quantities.2026-11-19T00:00:00Z): 1
  date_1905 (int | None; raw campsites.32804.quantities.2026-11-20T00:00:00Z): 1
  price_444 (int | None; raw campsites.32804.quantities.2026-11-21T00:00:00Z): 1
  date_1906 (int | None; raw campsites.32804.quantities.2026-11-22T00:00:00Z): 1
  date_1907 (int | None; raw campsites.32804.quantities.2026-11-23T00:00:00Z): 1
  price_445 (int | None; raw campsites.32804.quantities.2026-11-24T00:00:00Z): 1
  date_1908 (int | None; raw campsites.32804.quantities.2026-11-25T00:00:00Z): 0
  date_1909 (int | None; raw campsites.32804.quantities.2026-11-26T00:00:00Z): 0
  date_1910 (int | None; raw campsites.32804.quantities.2026-11-27T00:00:00Z): 0
  date_1911 (int | None; raw campsites.32804.quantities.2026-11-28T00:00:00Z): 0
  date_1912 (int | None; raw campsites.32804.quantities.2026-11-29T00:00:00Z): 1
  price_446 (int | None; raw campsites.32804.quantities.2026-11-30T00:00:00Z): 1
  campsites_32804_campsite_type (str | None; raw campsites.32804.campsite_type): 'STANDARD ELECTRIC'
  campsites_32804_type_of_use (str | None; raw campsites.32804.type_of_use): 'Overnight'
  campsites_32804_min_num_people (int | None; raw campsites.32804.min_num_people): 1
  campsites_32804_max_num_people (int | None; raw campsites.32804.max_num_people): 8
  rating_42 (str | None; raw campsites.32804.capacity_rating): 'Single'
  campsites_32804_hide_external (bool | None; raw campsites.32804.hide_external): False
  description_22 (None; raw campsites.32804.campsite_rules): None
  campsites_32804_supplemental_camping (None; raw campsites.32804.supplemental_camping): None
  id_69 (str | None; raw campsites.32890.campsite_id): '32890'
  campsites_32890_site (str | None; raw campsites.32890.site): '11'
  campsites_32890_loop (str | None; raw campsites.32890.loop): 'ALPINE RIDGE '
  campsites_32890_campsite_reserve_type (str | None; raw campsites.32890.campsite_reserve_type): 'Site-Specific'
  date_1913 (str | None; raw campsites.32890.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1914 (str | None; raw campsites.32890.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_1915 (str | None; raw campsites.32890.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_1916 (str | None; raw campsites.32890.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_1917 (str | None; raw campsites.32890.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_1918 (str | None; raw campsites.32890.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_1919 (str | None; raw campsites.32890.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_1920 (str | None; raw campsites.32890.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_1921 (str | None; raw campsites.32890.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_1922 (str | None; raw campsites.32890.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_1923 (str | None; raw campsites.32890.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_1924 (str | None; raw campsites.32890.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_1925 (str | None; raw campsites.32890.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_1926 (str | None; raw campsites.32890.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_1927 (str | None; raw campsites.32890.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_1928 (str | None; raw campsites.32890.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_1929 (str | None; raw campsites.32890.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_1930 (str | None; raw campsites.32890.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_1931 (str | None; raw campsites.32890.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_1932 (str | None; raw campsites.32890.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_1933 (str | None; raw campsites.32890.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_1934 (str | None; raw campsites.32890.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_1935 (str | None; raw campsites.32890.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_1936 (str | None; raw campsites.32890.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_1937 (str | None; raw campsites.32890.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_1938 (str | None; raw campsites.32890.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_1939 (str | None; raw campsites.32890.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_1940 (str | None; raw campsites.32890.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_1941 (str | None; raw campsites.32890.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_1942 (str | None; raw campsites.32890.availabilities.2026-11-30T00:00:00Z): 'Closed'
  date_1943 (int | None; raw campsites.32890.quantities.2026-11-01T00:00:00Z): 1
  price_447 (int | None; raw campsites.32890.quantities.2026-11-02T00:00:00Z): 1
  price_448 (int | None; raw campsites.32890.quantities.2026-11-03T00:00:00Z): 1
  price_449 (int | None; raw campsites.32890.quantities.2026-11-04T00:00:00Z): 1
  price_450 (int | None; raw campsites.32890.quantities.2026-11-05T00:00:00Z): 1
  date_1944 (int | None; raw campsites.32890.quantities.2026-11-06T00:00:00Z): 1
  date_1945 (int | None; raw campsites.32890.quantities.2026-11-07T00:00:00Z): 1
  price_451 (int | None; raw campsites.32890.quantities.2026-11-08T00:00:00Z): 1
  price_452 (int | None; raw campsites.32890.quantities.2026-11-09T00:00:00Z): 1
  price_453 (int | None; raw campsites.32890.quantities.2026-11-10T00:00:00Z): 1
  price_454 (int | None; raw campsites.32890.quantities.2026-11-11T00:00:00Z): 1
  price_455 (int | None; raw campsites.32890.quantities.2026-11-12T00:00:00Z): 1
  date_1946 (int | None; raw campsites.32890.quantities.2026-11-13T00:00:00Z): 1
  price_456 (int | None; raw campsites.32890.quantities.2026-11-14T00:00:00Z): 1
  date_1947 (int | None; raw campsites.32890.quantities.2026-11-15T00:00:00Z): 1
  date_1948 (int | None; raw campsites.32890.quantities.2026-11-16T00:00:00Z): 1
  price_457 (int | None; raw campsites.32890.quantities.2026-11-17T00:00:00Z): 1
  date_1949 (int | None; raw campsites.32890.quantities.2026-11-18T00:00:00Z): 1
  price_458 (int | None; raw campsites.32890.quantities.2026-11-19T00:00:00Z): 1
  price_459 (int | None; raw campsites.32890.quantities.2026-11-20T00:00:00Z): 1
  count_89 (int | None; raw campsites.32890.quantities.2026-11-21T00:00:00Z): 1
  date_1950 (int | None; raw campsites.32890.quantities.2026-11-22T00:00:00Z): 1
  date_1951 (int | None; raw campsites.32890.quantities.2026-11-23T00:00:00Z): 1
  date_1952 (int | None; raw campsites.32890.quantities.2026-11-24T00:00:00Z): 1
  date_1953 (int | None; raw campsites.32890.quantities.2026-11-25T00:00:00Z): 1
  date_1954 (int | None; raw campsites.32890.quantities.2026-11-26T00:00:00Z): 1
  price_460 (int | None; raw campsites.32890.quantities.2026-11-27T00:00:00Z): 1
  price_461 (int | None; raw campsites.32890.quantities.2026-11-28T00:00:00Z): 1
  price_462 (int | None; raw campsites.32890.quantities.2026-11-29T00:00:00Z): 1
  price_463 (int | None; raw campsites.32890.quantities.2026-11-30T00:00:00Z): 1
  campsites_32890_campsite_type (str | None; raw campsites.32890.campsite_type): 'STANDARD ELECTRIC'
  campsites_32890_type_of_use (str | None; raw campsites.32890.type_of_use): 'Overnight'
  campsites_32890_min_num_people (int | None; raw campsites.32890.min_num_people): 1
  campsites_32890_max_num_people (int | None; raw campsites.32890.max_num_people): 8
  rating_43 (str | None; raw campsites.32890.capacity_rating): 'Single'
  campsites_32890_hide_external (bool | None; raw campsites.32890.hide_external): False
  description_23 (None; raw campsites.32890.campsite_rules): None
  campsites_32890_supplemental_camping (None; raw campsites.32890.supplemental_camping): None
  id_70 (str | None; raw campsites.32906.campsite_id): '32906'
  id_71 (str | None; raw campsites.32906.site): '45'
  campsites_32906_loop (str | None; raw campsites.32906.loop): 'ALPINE RIDGE '
  id_72 (str | None; raw campsites.32906.campsite_reserve_type): 'Site-Specific'
  date_1955 (str | None; raw campsites.32906.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_1956 (str | None; raw campsites.32906.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_1957 (str | None; raw campsites.32906.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_1958 (str | None; raw campsites.32906.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_1959 (str | None; raw campsites.32906.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_1960 (str | None; raw campsites.32906.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_1961 (str | None; raw campsites.32906.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_1962 (str | None; raw campsites.32906.availabilities.2026-11-08T00:00:00Z): 'Reserved'
  date_1963 (str | None; raw campsites.32906.availabilities.2026-11-09T00:00:00Z): 'Reserved'
  date_1964 (str | None; raw campsites.32906.availabilities.2026-11-10T00:00:00Z): 'Reserved'
  date_1965 (str | None; raw campsites.32906.availabilities.2026-11-11T00:00:00Z): 'Reserved'
  date_1966 (str | None; raw campsites.32906.availabilities.2026-11-12T00:00:00Z): 'Reserved'
  date_1967 (str | None; raw campsites.32906.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_1968 (str | None; raw campsites.32906.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_1969 (str | None; raw campsites.32906.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_1970 (str | None; raw campsites.32906.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_1971 (str | None; raw campsites.32906.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_1972 (str | None; raw campsites.32906.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_1973 (str | None; raw campsites.32906.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_1974 (str | None; raw campsites.32906.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_1975 (str | None; raw campsites.32906.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_1976 (str | None; raw campsites.32906.availabilities.2026-11-22T00:00:00Z): 'Available'
  date_1977 (str | None; raw campsites.32906.availabilities.2026-11-23T00:00:00Z): 'Available'
  date_1978 (str | None; raw campsites.32906.availabilities.2026-11-24T00:00:00Z): 'Available'
  date_1979 (str | None; raw campsites.32906.availabilities.2026-11-25T00:00:00Z): 'Available'
  date_1980 (str | None; raw campsites.32906.availabilities.2026-11-26T00:00:00Z): 'Available'
  date_1981 (str | None; raw campsites.32906.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_1982 (str | None; raw campsites.32906.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_1983 (str | None; raw campsites.32906.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_1984 (str | None; raw campsites.32906.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_464 (int | None; raw campsites.32906.quantities.2026-11-01T00:00:00Z): 1
  price_465 (int | None; raw campsites.32906.quantities.2026-11-02T00:00:00Z): 1
  price_466 (int | None; raw campsites.32906.quantities.2026-11-03T00:00:00Z): 1
  price_467 (int | None; raw campsites.32906.quantities.2026-11-04T00:00:00Z): 1
  date_1985 (int | None; raw campsites.32906.quantities.2026-11-05T00:00:00Z): 1
  price_468 (int | None; raw campsites.32906.quantities.2026-11-06T00:00:00Z): 0
  date_1986 (int | None; raw campsites.32906.quantities.2026-11-07T00:00:00Z): 0
  date_1987 (int | None; raw campsites.32906.quantities.2026-11-08T00:00:00Z): 0
  date_1988 (int | None; raw campsites.32906.quantities.2026-11-09T00:00:00Z): 0
  date_1989 (int | None; raw campsites.32906.quantities.2026-11-10T00:00:00Z): 0
  date_1990 (int | None; raw campsites.32906.quantities.2026-11-11T00:00:00Z): 0
  price_469 (int | None; raw campsites.32906.quantities.2026-11-12T00:00:00Z): 0
  price_470 (int | None; raw campsites.32906.quantities.2026-11-13T00:00:00Z): 0
  date_1991 (int | None; raw campsites.32906.quantities.2026-11-14T00:00:00Z): 0
  price_471 (int | None; raw campsites.32906.quantities.2026-11-15T00:00:00Z): 0
  price_472 (int | None; raw campsites.32906.quantities.2026-11-16T00:00:00Z): 0
  date_1992 (int | None; raw campsites.32906.quantities.2026-11-17T00:00:00Z): 0
  date_1993 (int | None; raw campsites.32906.quantities.2026-11-18T00:00:00Z): 0
  price_473 (int | None; raw campsites.32906.quantities.2026-11-19T00:00:00Z): 0
  date_1994 (int | None; raw campsites.32906.quantities.2026-11-20T00:00:00Z): 1
  date_1995 (int | None; raw campsites.32906.quantities.2026-11-21T00:00:00Z): 1
  price_474 (int | None; raw campsites.32906.quantities.2026-11-22T00:00:00Z): 1
  price_475 (int | None; raw campsites.32906.quantities.2026-11-23T00:00:00Z): 1
  price_476 (int | None; raw campsites.32906.quantities.2026-11-24T00:00:00Z): 1
  price_477 (int | None; raw campsites.32906.quantities.2026-11-25T00:00:00Z): 1
  price_478 (int | None; raw campsites.32906.quantities.2026-11-26T00:00:00Z): 1
  price_479 (int | None; raw campsites.32906.quantities.2026-11-27T00:00:00Z): 1
  date_1996 (int | None; raw campsites.32906.quantities.2026-11-28T00:00:00Z): 1
  price_480 (int | None; raw campsites.32906.quantities.2026-11-29T00:00:00Z): 1
  date_1997 (int | None; raw campsites.32906.quantities.2026-11-30T00:00:00Z): 1
  campsites_32906_campsite_type (str | None; raw campsites.32906.campsite_type): 'STANDARD ELECTRIC'
  campsites_32906_type_of_use (str | None; raw campsites.32906.type_of_use): 'Overnight'
  campsites_32906_min_num_people (int | None; raw campsites.32906.min_num_people): 1
  campsites_32906_max_num_people (int | None; raw campsites.32906.max_num_people): 8
  rating_44 (str | None; raw campsites.32906.capacity_rating): 'Single'
  campsites_32906_hide_external (bool | None; raw campsites.32906.hide_external): False
  description_24 (None; raw campsites.32906.campsite_rules): None
  campsites_32906_supplemental_camping (None; raw campsites.32906.supplemental_camping): None
  id_73 (str | None; raw campsites.32929.campsite_id): '32929'
  campsites_32929_site (str | None; raw campsites.32929.site): '10'
  campsites_32929_loop (str | None; raw campsites.32929.loop): 'ALPINE RIDGE '
  campsites_32929_campsite_reserve_type (str | None; raw campsites.32929.campsite_reserve_type): 'Site-Specific'
  date_1998 (str | None; raw campsites.32929.availabilities.2026-11-01T00:00:00Z): 'Closed'
  date_1999 (str | None; raw campsites.32929.availabilities.2026-11-02T00:00:00Z): 'Closed'
  date_2000 (str | None; raw campsites.32929.availabilities.2026-11-03T00:00:00Z): 'Closed'
  date_2001 (str | None; raw campsites.32929.availabilities.2026-11-04T00:00:00Z): 'Closed'
  date_2002 (str | None; raw campsites.32929.availabilities.2026-11-05T00:00:00Z): 'Closed'
  date_2003 (str | None; raw campsites.32929.availabilities.2026-11-06T00:00:00Z): 'Closed'
  date_2004 (str | None; raw campsites.32929.availabilities.2026-11-07T00:00:00Z): 'Closed'
  date_2005 (str | None; raw campsites.32929.availabilities.2026-11-08T00:00:00Z): 'Closed'
  date_2006 (str | None; raw campsites.32929.availabilities.2026-11-09T00:00:00Z): 'Closed'
  date_2007 (str | None; raw campsites.32929.availabilities.2026-11-10T00:00:00Z): 'Closed'
  date_2008 (str | None; raw campsites.32929.availabilities.2026-11-11T00:00:00Z): 'Closed'
  date_2009 (str | None; raw campsites.32929.availabilities.2026-11-12T00:00:00Z): 'Closed'
  date_2010 (str | None; raw campsites.32929.availabilities.2026-11-13T00:00:00Z): 'Closed'
  date_2011 (str | None; raw campsites.32929.availabilities.2026-11-14T00:00:00Z): 'Closed'
  date_2012 (str | None; raw campsites.32929.availabilities.2026-11-15T00:00:00Z): 'Closed'
  date_2013 (str | None; raw campsites.32929.availabilities.2026-11-16T00:00:00Z): 'Closed'
  date_2014 (str | None; raw campsites.32929.availabilities.2026-11-17T00:00:00Z): 'Closed'
  date_2015 (str | None; raw campsites.32929.availabilities.2026-11-18T00:00:00Z): 'Closed'
  date_2016 (str | None; raw campsites.32929.availabilities.2026-11-19T00:00:00Z): 'Closed'
  date_2017 (str | None; raw campsites.32929.availabilities.2026-11-20T00:00:00Z): 'Closed'
  date_2018 (str | None; raw campsites.32929.availabilities.2026-11-21T00:00:00Z): 'Closed'
  date_2019 (str | None; raw campsites.32929.availabilities.2026-11-22T00:00:00Z): 'Closed'
  date_2020 (str | None; raw campsites.32929.availabilities.2026-11-23T00:00:00Z): 'Closed'
  date_2021 (str | None; raw campsites.32929.availabilities.2026-11-24T00:00:00Z): 'Closed'
  date_2022 (str | None; raw campsites.32929.availabilities.2026-11-25T00:00:00Z): 'Closed'
  date_2023 (str | None; raw campsites.32929.availabilities.2026-11-26T00:00:00Z): 'Closed'
  date_2024 (str | None; raw campsites.32929.availabilities.2026-11-27T00:00:00Z): 'Closed'
  date_2025 (str | None; raw campsites.32929.availabilities.2026-11-28T00:00:00Z): 'Closed'
  date_2026 (str | None; raw campsites.32929.availabilities.2026-11-29T00:00:00Z): 'Closed'
  date_2027 (str | None; raw campsites.32929.availabilities.2026-11-30T00:00:00Z): 'Closed'
  price_481 (int | None; raw campsites.32929.quantities.2026-11-01T00:00:00Z): 1
  price_482 (int | None; raw campsites.32929.quantities.2026-11-02T00:00:00Z): 1
  price_483 (int | None; raw campsites.32929.quantities.2026-11-03T00:00:00Z): 1
  count_90 (int | None; raw campsites.32929.quantities.2026-11-04T00:00:00Z): 1
  price_484 (int | None; raw campsites.32929.quantities.2026-11-05T00:00:00Z): 1
  count_91 (int | None; raw campsites.32929.quantities.2026-11-06T00:00:00Z): 1
  price_485 (int | None; raw campsites.32929.quantities.2026-11-07T00:00:00Z): 1
  price_486 (int | None; raw campsites.32929.quantities.2026-11-08T00:00:00Z): 1
  price_487 (int | None; raw campsites.32929.quantities.2026-11-09T00:00:00Z): 1
  price_488 (int | None; raw campsites.32929.quantities.2026-11-10T00:00:00Z): 1
  price_489 (int | None; raw campsites.32929.quantities.2026-11-11T00:00:00Z): 1
  price_490 (int | None; raw campsites.32929.quantities.2026-11-12T00:00:00Z): 1
  price_491 (int | None; raw campsites.32929.quantities.2026-11-13T00:00:00Z): 1
  price_492 (int | None; raw campsites.32929.quantities.2026-11-14T00:00:00Z): 1
  price_493 (int | None; raw campsites.32929.quantities.2026-11-15T00:00:00Z): 1
  price_494 (int | None; raw campsites.32929.quantities.2026-11-16T00:00:00Z): 1
  price_495 (int | None; raw campsites.32929.quantities.2026-11-17T00:00:00Z): 1
  price_496 (int | None; raw campsites.32929.quantities.2026-11-18T00:00:00Z): 1
  price_497 (int | None; raw campsites.32929.quantities.2026-11-19T00:00:00Z): 1
  price_498 (int | None; raw campsites.32929.quantities.2026-11-20T00:00:00Z): 1
  price_499 (int | None; raw campsites.32929.quantities.2026-11-21T00:00:00Z): 1
  price_500 (int | None; raw campsites.32929.quantities.2026-11-22T00:00:00Z): 1
  price_501 (int | None; raw campsites.32929.quantities.2026-11-23T00:00:00Z): 1
  price_502 (int | None; raw campsites.32929.quantities.2026-11-24T00:00:00Z): 1
  price_503 (int | None; raw campsites.32929.quantities.2026-11-25T00:00:00Z): 1
  price_504 (int | None; raw campsites.32929.quantities.2026-11-26T00:00:00Z): 1
  price_505 (int | None; raw campsites.32929.quantities.2026-11-27T00:00:00Z): 1
  price_506 (int | None; raw campsites.32929.quantities.2026-11-28T00:00:00Z): 1
  price_507 (int | None; raw campsites.32929.quantities.2026-11-29T00:00:00Z): 1
  price_508 (int | None; raw campsites.32929.quantities.2026-11-30T00:00:00Z): 1
  campsites_32929_campsite_type (str | None; raw campsites.32929.campsite_type): 'STANDARD ELECTRIC'
  campsites_32929_type_of_use (str | None; raw campsites.32929.type_of_use): 'Overnight'
  campsites_32929_min_num_people (int | None; raw campsites.32929.min_num_people): 1
  campsites_32929_max_num_people (int | None; raw campsites.32929.max_num_people): 8
  rating_45 (str | None; raw campsites.32929.capacity_rating): 'Single'
  campsites_32929_hide_external (bool | None; raw campsites.32929.hide_external): False
  campsites_32929_campsite_rules (None; raw campsites.32929.campsite_rules): None
  campsites_32929_supplemental_camping (None; raw campsites.32929.supplemental_camping): None
  id_74 (str | None; raw campsites.32939.campsite_id): '32939'
  campsites_32939_site (str | None; raw campsites.32939.site): '44'
  campsites_32939_loop (str | None; raw campsites.32939.loop): 'ALPINE RIDGE '
  id_75 (str | None; raw campsites.32939.campsite_reserve_type): 'Site-Specific'
  date_2028 (str | None; raw campsites.32939.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_2029 (str | None; raw campsites.32939.availabilities.2026-11-02T00:00:00Z): 'Reserved'
  date_2030 (str | None; raw campsites.32939.availabilities.2026-11-03T00:00:00Z): 'Reserved'
  date_2031 (str | None; raw campsites.32939.availabilities.2026-11-04T00:00:00Z): 'Reserved'
  date_2032 (str | None; raw campsites.32939.availabilities.2026-11-05T00:00:00Z): 'Reserved'
  date_2033 (str | None; raw campsites.32939.availabilities.2026-11-06T00:00:00Z): 'Reserved'
  date_2034 (str | None; raw campsites.32939.availabilities.2026-11-07T00:00:00Z): 'Reserved'
  date_2035 (str | None; raw campsites.32939.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_2036 (str | None; raw campsites.32939.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_2037 (str | None; raw campsites.32939.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_2038 (str | None; raw campsites.32939.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_2039 (str | None; raw campsites.32939.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_2040 (str | None; raw campsites.32939.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_2041 (str | None; raw campsites.32939.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_2042 (str | None; raw campsites.32939.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_2043 (str | None; raw campsites.32939.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_2044 (str | None; raw campsites.32939.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_2045 (str | None; raw campsites.32939.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_2046 (str | None; raw campsites.32939.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_2047 (str | None; raw campsites.32939.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_2048 (str | None; raw campsites.32939.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_2049 (str | None; raw campsites.32939.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_2050 (str | None; raw campsites.32939.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_2051 (str | None; raw campsites.32939.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_2052 (str | None; raw campsites.32939.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_2053 (str | None; raw campsites.32939.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_2054 (str | None; raw campsites.32939.availabilities.2026-11-27T00:00:00Z): 'Available'
  date_2055 (str | None; raw campsites.32939.availabilities.2026-11-28T00:00:00Z): 'Available'
  date_2056 (str | None; raw campsites.32939.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_2057 (str | None; raw campsites.32939.availabilities.2026-11-30T00:00:00Z): 'Available'
  price_509 (int | None; raw campsites.32939.quantities.2026-11-01T00:00:00Z): 0
  price_510 (int | None; raw campsites.32939.quantities.2026-11-02T00:00:00Z): 0
  date_2058 (int | None; raw campsites.32939.quantities.2026-11-03T00:00:00Z): 0
  price_511 (int | None; raw campsites.32939.quantities.2026-11-04T00:00:00Z): 0
  date_2059 (int | None; raw campsites.32939.quantities.2026-11-05T00:00:00Z): 0
  date_2060 (int | None; raw campsites.32939.quantities.2026-11-06T00:00:00Z): 0
  price_512 (int | None; raw campsites.32939.quantities.2026-11-07T00:00:00Z): 0
  date_2061 (int | None; raw campsites.32939.quantities.2026-11-08T00:00:00Z): 1
  price_513 (int | None; raw campsites.32939.quantities.2026-11-09T00:00:00Z): 1
  date_2062 (int | None; raw campsites.32939.quantities.2026-11-10T00:00:00Z): 1
  price_514 (int | None; raw campsites.32939.quantities.2026-11-11T00:00:00Z): 1
  count_92 (int | None; raw campsites.32939.quantities.2026-11-12T00:00:00Z): 1
  campsites_32939_quantities_2026_11_13T00_00_00Z (int | None; raw campsites.32939.quantities.2026-11-13T00:00:00Z): 1
  date_2063 (int | None; raw campsites.32939.quantities.2026-11-14T00:00:00Z): 1
  price_515 (int | None; raw campsites.32939.quantities.2026-11-15T00:00:00Z): 1
  price_516 (int | None; raw campsites.32939.quantities.2026-11-16T00:00:00Z): 1
  date_2064 (int | None; raw campsites.32939.quantities.2026-11-17T00:00:00Z): 1
  date_2065 (int | None; raw campsites.32939.quantities.2026-11-18T00:00:00Z): 1
  date_2066 (int | None; raw campsites.32939.quantities.2026-11-19T00:00:00Z): 1
  price_517 (int | None; raw campsites.32939.quantities.2026-11-20T00:00:00Z): 1
  date_2067 (int | None; raw campsites.32939.quantities.2026-11-21T00:00:00Z): 1
  date_2068 (int | None; raw campsites.32939.quantities.2026-11-22T00:00:00Z): 0
  price_518 (int | None; raw campsites.32939.quantities.2026-11-23T00:00:00Z): 0
  price_519 (int | None; raw campsites.32939.quantities.2026-11-24T00:00:00Z): 0
  price_520 (int | None; raw campsites.32939.quantities.2026-11-25T00:00:00Z): 0
  date_2069 (int | None; raw campsites.32939.quantities.2026-11-26T00:00:00Z): 0
  date_2070 (int | None; raw campsites.32939.quantities.2026-11-27T00:00:00Z): 1
  date_2071 (int | None; raw campsites.32939.quantities.2026-11-28T00:00:00Z): 1
  date_2072 (int | None; raw campsites.32939.quantities.2026-11-29T00:00:00Z): 1
  date_2073 (int | None; raw campsites.32939.quantities.2026-11-30T00:00:00Z): 1
  campsites_32939_campsite_type (str | None; raw campsites.32939.campsite_type): 'STANDARD ELECTRIC'
  campsites_32939_type_of_use (str | None; raw campsites.32939.type_of_use): 'Overnight'
  campsites_32939_min_num_people (int | None; raw campsites.32939.min_num_people): 1
  campsites_32939_max_num_people (int | None; raw campsites.32939.max_num_people): 8
  rating_46 (str | None; raw campsites.32939.capacity_rating): 'Single'
  campsites_32939_hide_external (bool | None; raw campsites.32939.hide_external): False
  description_25 (None; raw campsites.32939.campsite_rules): None
  campsites_32939_supplemental_camping (None; raw campsites.32939.supplemental_camping): None
  id_76 (str | None; raw campsites.32971.campsite_id): '32971'
  id_77 (str | None; raw campsites.32971.site): '48'
  campsites_32971_loop (str | None; raw campsites.32971.loop): 'ALPINE RIDGE '
  id_78 (str | None; raw campsites.32971.campsite_reserve_type): 'Site-Specific'
  date_2074 (str | None; raw campsites.32971.availabilities.2026-11-01T00:00:00Z): 'Not Reservable'
  date_2075 (str | None; raw campsites.32971.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_2076 (str | None; raw campsites.32971.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_2077 (str | None; raw campsites.32971.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_2078 (str | None; raw campsites.32971.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_2079 (str | None; raw campsites.32971.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_2080 (str | None; raw campsites.32971.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_2081 (str | None; raw campsites.32971.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_2082 (str | None; raw campsites.32971.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_2083 (str | None; raw campsites.32971.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_2084 (str | None; raw campsites.32971.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_2085 (str | None; raw campsites.32971.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_2086 (str | None; raw campsites.32971.availabilities.2026-11-13T00:00:00Z): 'Reserved'
  date_2087 (str | None; raw campsites.32971.availabilities.2026-11-14T00:00:00Z): 'Reserved'
  date_2088 (str | None; raw campsites.32971.availabilities.2026-11-15T00:00:00Z): 'Reserved'
  date_2089 (str | None; raw campsites.32971.availabilities.2026-11-16T00:00:00Z): 'Reserved'
  date_2090 (str | None; raw campsites.32971.availabilities.2026-11-17T00:00:00Z): 'Reserved'
  date_2091 (str | None; raw campsites.32971.availabilities.2026-11-18T00:00:00Z): 'Reserved'
  date_2092 (str | None; raw campsites.32971.availabilities.2026-11-19T00:00:00Z): 'Reserved'
  date_2093 (str | None; raw campsites.32971.availabilities.2026-11-20T00:00:00Z): 'Reserved'
  date_2094 (str | None; raw campsites.32971.availabilities.2026-11-21T00:00:00Z): 'Reserved'
  date_2095 (str | None; raw campsites.32971.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_2096 (str | None; raw campsites.32971.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_2097 (str | None; raw campsites.32971.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_2098 (str | None; raw campsites.32971.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_2099 (str | None; raw campsites.32971.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_2100 (str | None; raw campsites.32971.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_2101 (str | None; raw campsites.32971.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_2102 (str | None; raw campsites.32971.availabilities.2026-11-29T00:00:00Z): 'Reserved'
  date_2103 (str | None; raw campsites.32971.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_2104 (int | None; raw campsites.32971.quantities.2026-11-01T00:00:00Z): 1
  date_2105 (int | None; raw campsites.32971.quantities.2026-11-02T00:00:00Z): 1
  price_521 (int | None; raw campsites.32971.quantities.2026-11-03T00:00:00Z): 1
  date_2106 (int | None; raw campsites.32971.quantities.2026-11-04T00:00:00Z): 1
  date_2107 (int | None; raw campsites.32971.quantities.2026-11-05T00:00:00Z): 1
  price_522 (int | None; raw campsites.32971.quantities.2026-11-06T00:00:00Z): 1
  price_523 (int | None; raw campsites.32971.quantities.2026-11-07T00:00:00Z): 1
  date_2108 (int | None; raw campsites.32971.quantities.2026-11-08T00:00:00Z): 1
  price_524 (int | None; raw campsites.32971.quantities.2026-11-09T00:00:00Z): 1
  price_525 (int | None; raw campsites.32971.quantities.2026-11-10T00:00:00Z): 1
  price_526 (int | None; raw campsites.32971.quantities.2026-11-11T00:00:00Z): 1
  price_527 (int | None; raw campsites.32971.quantities.2026-11-12T00:00:00Z): 1
  price_528 (int | None; raw campsites.32971.quantities.2026-11-13T00:00:00Z): 0
  price_529 (int | None; raw campsites.32971.quantities.2026-11-14T00:00:00Z): 0
  date_2109 (int | None; raw campsites.32971.quantities.2026-11-15T00:00:00Z): 0
  price_530 (int | None; raw campsites.32971.quantities.2026-11-16T00:00:00Z): 0
  date_2110 (int | None; raw campsites.32971.quantities.2026-11-17T00:00:00Z): 0
  price_531 (int | None; raw campsites.32971.quantities.2026-11-18T00:00:00Z): 0
  date_2111 (int | None; raw campsites.32971.quantities.2026-11-19T00:00:00Z): 0
  count_93 (int | None; raw campsites.32971.quantities.2026-11-20T00:00:00Z): 0
  date_2112 (int | None; raw campsites.32971.quantities.2026-11-21T00:00:00Z): 0
  price_532 (int | None; raw campsites.32971.quantities.2026-11-22T00:00:00Z): 0
  price_533 (int | None; raw campsites.32971.quantities.2026-11-23T00:00:00Z): 0
  date_2113 (int | None; raw campsites.32971.quantities.2026-11-24T00:00:00Z): 0
  price_534 (int | None; raw campsites.32971.quantities.2026-11-25T00:00:00Z): 0
  price_535 (int | None; raw campsites.32971.quantities.2026-11-26T00:00:00Z): 0
  date_2114 (int | None; raw campsites.32971.quantities.2026-11-27T00:00:00Z): 0
  date_2115 (int | None; raw campsites.32971.quantities.2026-11-28T00:00:00Z): 0
  price_536 (int | None; raw campsites.32971.quantities.2026-11-29T00:00:00Z): 0
  price_537 (int | None; raw campsites.32971.quantities.2026-11-30T00:00:00Z): 1
  campsites_32971_campsite_type (str | None; raw campsites.32971.campsite_type): 'STANDARD ELECTRIC'
  campsites_32971_type_of_use (str | None; raw campsites.32971.type_of_use): 'Overnight'
  campsites_32971_min_num_people (int | None; raw campsites.32971.min_num_people): 1
  campsites_32971_max_num_people (int | None; raw campsites.32971.max_num_people): 8
  rating_47 (str | None; raw campsites.32971.capacity_rating): 'Single'
  campsites_32971_hide_external (bool | None; raw campsites.32971.hide_external): False
  description_26 (None; raw campsites.32971.campsite_rules): None
  campsites_32971_supplemental_camping (None; raw campsites.32971.supplemental_camping): None
  id_79 (str | None; raw campsites.32982.campsite_id): '32982'
  id_80 (str | None; raw campsites.32982.site): '35'
  campsites_32982_loop (str | None; raw campsites.32982.loop): 'ALPINE RIDGE '
  campsites_32982_campsite_reserve_type (str | None; raw campsites.32982.campsite_reserve_type): 'Site-Specific'
  date_2116 (str | None; raw campsites.32982.availabilities.2026-11-01T00:00:00Z): 'Reserved'
  date_2117 (str | None; raw campsites.32982.availabilities.2026-11-02T00:00:00Z): 'Not Reservable'
  date_2118 (str | None; raw campsites.32982.availabilities.2026-11-03T00:00:00Z): 'Available'
  date_2119 (str | None; raw campsites.32982.availabilities.2026-11-04T00:00:00Z): 'Available'
  date_2120 (str | None; raw campsites.32982.availabilities.2026-11-05T00:00:00Z): 'Available'
  date_2121 (str | None; raw campsites.32982.availabilities.2026-11-06T00:00:00Z): 'Available'
  date_2122 (str | None; raw campsites.32982.availabilities.2026-11-07T00:00:00Z): 'Available'
  date_2123 (str | None; raw campsites.32982.availabilities.2026-11-08T00:00:00Z): 'Available'
  date_2124 (str | None; raw campsites.32982.availabilities.2026-11-09T00:00:00Z): 'Available'
  date_2125 (str | None; raw campsites.32982.availabilities.2026-11-10T00:00:00Z): 'Available'
  date_2126 (str | None; raw campsites.32982.availabilities.2026-11-11T00:00:00Z): 'Available'
  date_2127 (str | None; raw campsites.32982.availabilities.2026-11-12T00:00:00Z): 'Available'
  date_2128 (str | None; raw campsites.32982.availabilities.2026-11-13T00:00:00Z): 'Available'
  date_2129 (str | None; raw campsites.32982.availabilities.2026-11-14T00:00:00Z): 'Available'
  date_2130 (str | None; raw campsites.32982.availabilities.2026-11-15T00:00:00Z): 'Available'
  date_2131 (str | None; raw campsites.32982.availabilities.2026-11-16T00:00:00Z): 'Available'
  date_2132 (str | None; raw campsites.32982.availabilities.2026-11-17T00:00:00Z): 'Available'
  date_2133 (str | None; raw campsites.32982.availabilities.2026-11-18T00:00:00Z): 'Available'
  date_2134 (str | None; raw campsites.32982.availabilities.2026-11-19T00:00:00Z): 'Available'
  date_2135 (str | None; raw campsites.32982.availabilities.2026-11-20T00:00:00Z): 'Available'
  date_2136 (str | None; raw campsites.32982.availabilities.2026-11-21T00:00:00Z): 'Available'
  date_2137 (str | None; raw campsites.32982.availabilities.2026-11-22T00:00:00Z): 'Reserved'
  date_2138 (str | None; raw campsites.32982.availabilities.2026-11-23T00:00:00Z): 'Reserved'
  date_2139 (str | None; raw campsites.32982.availabilities.2026-11-24T00:00:00Z): 'Reserved'
  date_2140 (str | None; raw campsites.32982.availabilities.2026-11-25T00:00:00Z): 'Reserved'
  date_2141 (str | None; raw campsites.32982.availabilities.2026-11-26T00:00:00Z): 'Reserved'
  date_2142 (str | None; raw campsites.32982.availabilities.2026-11-27T00:00:00Z): 'Reserved'
  date_2143 (str | None; raw campsites.32982.availabilities.2026-11-28T00:00:00Z): 'Reserved'
  date_2144 (str | None; raw campsites.32982.availabilities.2026-11-29T00:00:00Z): 'Available'
  date_2145 (str | None; raw campsites.32982.availabilities.2026-11-30T00:00:00Z): 'Available'
  date_2146 (int | None; raw campsites.32982.quantities.2026-11-01T00:00:00Z): 0
  price_538 (int | None; raw campsites.32982.quantities.2026-11-02T00:00:00Z): 1
  price_539 (int | None; raw campsites.32982.quantities.2026-11-03T00:00:00Z): 1
  price_540 (int | None; raw campsites.32982.quantities.2026-11-04T00:00:00Z): 1
  price_541 (int | None; raw campsites.32982.quantities.2026-11-05T00:00:00Z): 1
  price_542 (int | None; raw campsites.32982.quantities.2026-11-06T00:00:00Z): 1
  price_543 (int | None; raw campsites.32982.quantities.2026-11-07T00:00:00Z): 1
  price_544 (int | None; raw campsites.32982.quantities.2026-11-08T00:00:00Z): 1
  campsites_32982_quantities_2026_11_09T00_00_00Z (int | None; raw campsites.32982.quantities.2026-11-09T00:00:00Z): 1
  date_2147 (int | None; raw campsites.32982.quantities.2026-11-10T00:00:00Z): 1
  price_545 (int | None; raw campsites.32982.quantities.2026-11-11T00:00:00Z): 1
  price_546 (int | None; raw campsites.32982.quantities.2026-11-12T00:00:00Z): 1
  price_547 (int | None; raw campsites.32982.quantities.2026-11-13T00:00:00Z): 1
  price_548 (int | None; raw campsites.32982.quantities.2026-11-14T00:00:00Z): 1
  price_549 (int | None; raw campsites.32982.quantities.2026-11-15T00:00:00Z): 1
  date_2148 (int | None; raw campsites.32982.quantities.2026-11-16T00:00:00Z): 1
  price_550 (int | None; raw campsites.32982.quantities.2026-11-17T00:00:00Z): 1
  campsites_32982_quantities_2026_11_18T00_00_00Z (int | None; raw campsites.32982.quantities.2026-11-18T00:00:00Z): 1
  price_551 (int | None; raw campsites.32982.quantities.2026-11-19T00:00:00Z): 1
  price_552 (int | None; raw campsites.32982.quantities.2026-11-20T00:00:00Z): 1
  price_553 (int | None; raw campsites.32982.quantities.2026-11-21T00:00:00Z): 1
  price_554 (int | None; raw campsites.32982.quantities.2026-11-22T00:00:00Z): 0
  date_2149 (int | None; raw campsites.32982.quantities.2026-11-23T00:00:00Z): 0
  price_555 (int | None; raw campsites.32982.quantities.2026-11-24T00:00:00Z): 0
  price_556 (int | None; raw campsites.32982.quantities.2026-11-25T00:00:00Z): 0
  price_557 (int | None; raw campsites.32982.quantities.2026-11-26T00:00:00Z): 0
  price_558 (int | None; raw campsites.32982.quantities.2026-11-27T00:00:00Z): 0
  price_559 (int | None; raw campsites.32982.quantities.2026-11-28T00:00:00Z): 0
  price_560 (int | None; raw campsites.32982.quantities.2026-11-29T00:00:00Z): 1
  price_561 (int | None; raw campsites.32982.quantities.2026-11-30T00:00:00Z): 1
  campsites_32982_campsite_type (str | None; raw campsites.32982.campsite_type): 'STANDARD ELECTRIC'
  campsites_32982_type_of_use (str | None; raw campsites.32982.type_of_use): 'Overnight'
  campsites_32982_min_num_people (int | None; raw campsites.32982.min_num_people): 1
  campsites_32982_max_num_people (int | None; raw campsites.32982.max_num_people): 8
  rating_48 (str | None; raw campsites.32982.capacity_rating): 'Single'
  campsites_32982_hide_external (bool | None; raw campsites.32982.hide_external): False
  campsites_32982_campsite_rules (None; raw campsites.32982.campsite_rules): None
  campsites_32982_supplemental_camping (None; raw campsites.32982.supplemental_camping): None
  count_94 (int | None; raw count): 48
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'Recreation.gov - Camping, Cabins, RVs, Permits, Passes & More'
  headings (list | None; raw headings): ['Recreation.gov', 'Find Your Next Adventure', 'Explore Destinations & Activities', 'Explore By State', 'Explore Most Popular Locations', 'Plan for Your Trip', 'Camping & Day Use', 'Interagency & Site Passes', 'Find Tours & Tickets', 'Christmas Tree Permits', 'Rent Gear and a Ride', 'Find Inspiratio
  links (list | None; raw links): [{'text': 'Alabama', 'href': 'https://www.recreation.gov/search?q=Alabama'}, {'text': 'Alaska', 'href': 'https://www.recreation.gov/search?q=Alaska'}, {'text': 'Arizona', 'href': 'https://www.recreation.gov/search?q=Arizona'}, {'text': 'Arkansas', 'href': 'https://www.recreation.gov/search?q=Arkansa
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ["We're here to help you dream up your next trip, figure out the details, and reserve experiences at over 3,600 facilities and 103,000 individual sites across the country. There's something for everyone on Recreation.gov, so get out there, experience the USA, and bring home a story!", 'Discover new 
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.recreation.gov/', 'mark_ms': 258.62, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
detail_asset(asset_id: int) -> list[DetailAssetRow]
```
Detail asset from GET /api/media/public/asset/{path_5}.
asset_id: id (path path_5); example '233415'
Returns DetailAssetRow rows:
  count (int | None; raw content_length): 3003205
  date (str | None; raw created_date): '2020-10-23T14:02:05Z'
  credits (str | None; raw credits): 'USACE'
  description (str | None; raw description): 'Camping'
  entity (str | None; raw entity): '233415_asset'
  id (str | None; raw entity_id): '233415'
  entity_type (str | None; raw entity_type): 'asset'
  height (str | None; raw height): '525'
  is_deactivated (bool | None; raw is_deactivated): False
  is_gallery (bool | None; raw is_gallery): True
  is_optimized (bool | None; raw is_optimized): True
  is_preview (bool | None; raw is_preview): False
  is_primary (bool | None; raw is_primary): False
  is_public (bool | None; raw is_public): True
  is_virtual_tour (bool | None; raw is_virtual_tour): False
  id_2 (str | None; raw media_id): '44a0c31f-6676-4b4f-bee9-085caca1ccfe'
  media_type (str | None; raw media_type): ''
  mime_type (str | None; raw mime_type): 'image/jpeg'
  optimized_height (int | None; raw optimized_height): 525
  count_2 (int | None; raw optimized_width): 700
  position (int | None; raw position): 4
  status (str | None; raw status): ''
  description_2 (str | None; raw sub_title): ''
  tenant_id (str | None; raw tenant_id): ''
  title (str | None; raw title): 'Campsites'
  date_2 (str | None; raw updated_date): '2025-10-15T05:43:17Z'
  uploaded_file_name (str | None; raw uploaded_file_name): 'top-loop-1.jpg'
  url (str | None; raw url): 'https://cdn.recreation.gov/public/2020/10/23/14/02/233415_db403de5-03a1-42c6-9935-74d4b2b708bd_700.webp'
  url_2 (str | None; raw url_x2): 'https://cdn.recreation.gov/public/2020/10/23/14/02/233415_db403de5-03a1-42c6-9935-74d4b2b708bd_1400.webp'
  width (str | None; raw width): '700'
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_campsites(filter: str, include_non_site_specific_campsites: bool, size: int, page: int) -> list[SearchCampsitesRow]
```
Search campsites from GET /api/search/campsites?fq={fq}&include_non_site_specific_campsites={include_non_site_specific_campsites}&size={size}&start={start}.
filter: filter (query fq); example 'asset_id:233415'
include_non_site_specific_campsites: query (query include_non_site_specific_campsites); example 'true'
size: size (query size); example '1000'
page: page (query start); example '0'
Returns SearchCampsitesRow rows:
  accessible (str | None; raw accessible): 'false'
  count (float | None; raw aggregate_cell_coverage): 3
  id (str | None; raw asset_id): '233415'
  title (str | None; raw asset_name): 'ALPINE RIDGE'
  asset_type (str | None; raw asset_type): 'Campground'
  attributes (list | None; raw attributes): [{'attribute_category': 'site_details', 'attribute_id': 0, 'attribute_name': 'Condition Rating', 'attribute_value': 'Good'}, {'attribute_category': 'site_details', 'attribute_id': 11, 'attribute_name': 'Checkin Time', 'attribute_value': '3:00 PM'}, {'attribute_category': 'site_details', 'attribute_i
  rating (float | None; raw average_rating): 5
  id_2 (str | None; raw campsite_id): '32515'
  campsite_reserve_type (str | None; raw campsite_reserve_type): 'Site-Specific'
  campsite_status (str | None; raw campsite_status): 'Open'
  city (str | None; raw city): 'Amity'
  country_code (str | None; raw country_code): 'United States'
  fee_templates_Off_Peak (str | None; raw fee_templates.Off Peak): 'Off PeakSTANDARD ELECTRIC'
  price (str | None; raw fee_templates.Peak): 'PeakSTANDARD ELECTRIC'
  price_2 (str | None; raw fee_templates.Transition): 'TransitionSTANDARD ELECTRIC'
  fee_templates_Walk_In (str | None; raw fee_templates.Walk In): 'Walk InSTANDARD ELECTRIC'
  latitude (str | None; raw latitude): '34.25968600000000'
  longitude (str | None; raw longitude): '-93.23197200000000'
  loop (str | None; raw loop): 'ALPINE RIDGE '
  title_2 (str | None; raw name): '01'
  notices (list | None; raw notices): [{'text': 'All sites Max Amps 50 - 20 feet to electricity.', 'type': 'warning'}]
  rating_2 (int | None; raw number_of_ratings): 2
  id_3 (str | None; raw org_id): '130'
  org_name (str | None; raw org_name): 'US Army Corps of Engineers'
  id_4 (str | None; raw parent_asset_id): '233415'
  title_3 (str | None; raw parent_asset_name): 'ALPINE RIDGE'
  parent_asset_type (str | None; raw parent_asset_type): 'campground'
  permitted_equipment (list | None; raw permitted_equipment): [{'equipment_name': 'Tent', 'max_length': 47}, {'equipment_name': 'RV', 'max_length': 47}, {'equipment_name': 'Trailer', 'max_length': 47}]
  url (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2019/02/11/22/14/32515_b97f82d9-36b4-4d15-a43b-123c07fed4c1_700.webp'
  price_3 (int | None; raw price_range.amount_max): 24
  price_4 (int | None; raw price_range.amount_min): 24
  price_5 (str | None; raw price_range.per_unit): 'night'
  price_6 (list | None; raw rates): [{'end_date': '2020-09-30T00:00:00Z', 'prices': [{'amount': 24, 'attribute': 'PeakSTANDARD ELECTRIC'}], 'rate_map': {'PeakSTANDARD ELECTRIC': {'group_fees': None, 'single_amount_fees': {'deposit': 0, 'holiday': 0, 'per_night': 24, 'per_person': 0, 'weekend': 0}}, 'PeakSTANDARD ELECTRICu18-00p0-00w0-
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Arkansas'
  type (str | None; raw type): 'STANDARD ELECTRIC'
  type_of_use (str | None; raw type_of_use): 'Overnight'
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_geo(filter: bool, filter_: str, q: str, filter__: int, size: int, sort: str, page: int) -> list[SearchGeoRow]
```
Search geo from GET /api/search/geo?exact={exact}&fq={fq}&q={q}&radius={radius}&size={size}&sort={sort}&start={start}.
filter: filter (query exact); example 'false'
filter_: filter (query fq); example '-entity_type:(tour OR timedentry_tour)'
q: query (query q); example 'Alpine Ridge'
filter__: filter (query radius); example '165'
size: size (query size); example '200'
sort: sort (query sort); example 'score'
page: page (query start); example '0'
Returns SearchGeoRow rows:
  count (int | None; raw accessible_campsites_count): 1
  rating (float | None; raw aggregate_cell_coverage): 2.479768790261594
  rating_2 (float | None; raw average_rating): 4.4362745
  count_2 (int | None; raw campsite_accessible): 1
  campsite_reserve_type (list | None; raw campsite_reserve_type): ['Site-Specific']
  campsite_type_of_use (list | None; raw campsite_type_of_use): ['Overnight']
  count_3 (str | None; raw campsites_count): '48'
  city (str | None; raw city): 'Amity'
  country_code (str | None; raw country_code): 'United States'
  description (str | None; raw description): 'Alpine Ridge Campground sits on the banks of DeGray Lake in the foothills of the Quachita Mountains. The lake attracts visitors far and wide for fishing tournaments, triathlons, water sports and more.\nThe DeGray Lake Resort State Park offers golf cou'
  distance (str | None; raw distance): '0.00'
  id (str | None; raw entity_id): '233415'
  entity_type (str | None; raw entity_type): 'campground'
  date (str | None; raw go_live_date): '2018-09-30T00:00:00Z'
  has_lottery (bool | None; raw has_lottery): False
  id_2 (str | None; raw id): '233415_asset'
  latitude (str | None; raw latitude): '34.25861110000000'
  longitude (str | None; raw longitude): '-93.22833330000000'
  title (str | None; raw name): 'ALPINE RIDGE'
  count_4 (int | None; raw number_of_ratings): 204
  id_3 (str | None; raw org_id): '130'
  org_name (str | None; raw org_name): 'US Army Corps of Engineers'
  id_4 (str | None; raw parent_id): '149'
  parent_name (str | None; raw parent_name): 'Degray Lake'
  url (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2020/10/22/12/31/233415_73e8dcfa-d56b-4e75-b2f0-b6b383b6373a_700.webp'
  price (int | None; raw price_range.amount_max): 24
  price_2 (int | None; raw price_range.amount_min): 24
  price_3 (str | None; raw price_range.per_unit): 'night'
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Arkansas'
  type (str | None; raw type): 'STANDARD'
  count_5 (str | None; raw campgrounds_count): None
  count_6 (str | None; raw activitypass_count): None
  count_7 (str | None; raw ticket_facilities_count): None
  id_5 (str | None; raw park_pass_facility_id): None
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.recreation.gov/search?q=Alpine%20Ridge', 'mark_ms': 12590.81, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
other_aggregate(location_id: int, location_type: str) -> list[OtherAggregateRow]
```
Other aggregate from GET /api/ratingreview/aggregate?location_id={location_id}&location_type={location_type}.
location_id: query (query location_id); example '233415'
location_type: query (query location_type); example 'Campground'
Returns OtherAggregateRow rows:
  rating (float | None; raw average_rating): 2.6515151515151514
  rating_2 (str | None; raw carrier): 'Verizon'
  count (int | None; raw number_of_ratings): 66
  count_2 (int | None; raw star_counts.0): 1
  count_3 (int | None; raw star_counts.1): 6
  count_4 (int | None; raw star_counts.2): 19
  count_5 (int | None; raw star_counts.3): 29
  count_6 (int | None; raw star_counts.4): 11
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}, {'kind': 'click', 'target': 'DIV Ratings & Reviews', 'page_url': 'https://www.recreation.gov/camping/campgrounds/233415', 'index': 25, 'mark_ms': 32050.16, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_results(filter: str) -> list[SearchResultsRow]
```
Search results from GET /api/search?fq={fq}.
filter: filter (query fq); example 'id:233415_asset'
Returns SearchResultsRow rows:
  count (int | None; raw accessible_campsites_count): 1
  activities (list | None; raw activities): [{'activity_description': '', 'activity_fee_description': '', 'activity_id': 34, 'activity_name': 'SWIMMING SITE'}, {'activity_description': '', 'activity_fee_description': '', 'activity_id': 11, 'activity_name': 'FISHING'}, {'activity_description': 'Camping', 'activity_fee_description': 'Camping', 
  addresses (list | None; raw addresses): [{'address_type': 'Default', 'city': 'ARKADELPHIA', 'country_code': 'USA', 'postal_code': '71923-9364', 'state_code': 'AR', 'street_address1': '729 CHANNEL RD.', 'street_address2': '', 'street_address3': ''}]
  aggregate_cell_coverage (float | None; raw aggregate_cell_coverage): 2.479768790261594
  rating (float | None; raw average_rating): 4.4362745
  count_2 (int | None; raw campsite_accessible): 1
  campsite_equipment_name (list | None; raw campsite_equipment_name): ['Tent', 'RV', 'Trailer']
  campsite_max_vehicle_length (int | None; raw campsite_max_vehicle_length): 65
  campsite_reserve_type (list | None; raw campsite_reserve_type): ['Site-Specific']
  campsite_type_of_use (list | None; raw campsite_type_of_use): ['Overnight']
  count_3 (str | None; raw campsites_count): '48'
  city (str | None; raw city): 'Amity'
  country_code (str | None; raw country_code): 'United States'
  description (str | None; raw description): "Alpine Ridge Campground sits on the banks of DeGray Lake in the foothills of the Quachita Mountains. The lake attracts visitors far and wide for fishing tournaments, triathlons, water sports and more.\nThe DeGray Lake Resort State Park offers golf courses, tennis courts, horseback riding trails and
  description_2 (str | None; raw directions): 'From Interstate 30, take exit 73 and merge onto State Highway 8 west for 19 miles. Turn right on Fendley Road and continue 8.5 miles to the campground.'
  id (str | None; raw entity_id): '233415'
  entity_type (str | None; raw entity_type): 'campground'
  date (str | None; raw go_live_date): '2018-09-30T00:00:00Z'
  has_lottery (bool | None; raw has_lottery): False
  description_3 (str | None; raw html_description): "Alpine Ridge Campground sits on the banks of DeGray Lake in the foothills of the Quachita Mountains. The lake attracts visitors far and wide for fishing tournaments, triathlons, water sports and more.\nThe DeGray Lake Resort State Park offers golf courses, tennis courts, horseback riding trails and
  id_2 (str | None; raw id): '233415_asset'
  latitude (str | None; raw latitude): '34.25861110000000'
  url (list | None; raw links): [{'description': 'Arkansas State Tourism', 'link_type': 'Other', 'title': 'Arkansas State Tourism', 'url': 'http://www.arkansas.com'}, {'description': 'Arkansas State Road Conditions', 'link_type': 'Other', 'title': 'Arkansas State Road Conditions', 'url': 'http://www.arkansashighways.com'}]
  longitude (str | None; raw longitude): '-93.22833330000000'
  name (str | None; raw name): 'ALPINE RIDGE'
  notices (list | None; raw notices): [{'text': '<p><strong>Check-Out time is 1:00 pm and Check-In time is 3:00 pm. </strong></p>\n', 'type': 'warning'}, {'text': '<p>During the <strong>Non-Peak season</strong> certain campsites and loops will be closed. Reservations longer than 14 days will require an approved extension. Extensions can
  rating_2 (int | None; raw number_of_ratings): 204
  id_3 (str | None; raw org_id): '130'
  org_name (str | None; raw org_name): 'US Army Corps of Engineers'
  id_4 (str | None; raw parent_id): '149'
  parent_name (str | None; raw parent_name): 'Degray Lake'
  parent_type (str | None; raw parent_type): 'recarea'
  url_2 (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2020/10/22/12/31/233415_73e8dcfa-d56b-4e75-b2f0-b6b383b6373a_700.webp'
  price (int | None; raw price_range.amount_max): 24
  price_2 (int | None; raw price_range.amount_min): 24
  price_3 (str | None; raw price_range.per_unit): 'night'
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Arkansas'
  time_zone (str | None; raw time_zone): 'America/Chicago'
  type (str | None; raw type): 'STANDARD'
  count_4 (str | None; raw campgrounds_count): None
  url_3 (str | None; raw official_site_url): None
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
list_homepage() -> list[ListHomepageRow]
```
List homepage from GET /api/g_ba2/content/homepage.
Returns ListHomepageRow rows:
  id (str | None; raw id): '1336'
  title (str | None; raw article_title): 'Top Locations to Stargaze on Public Lands'
  description (str | None; raw hero_image_alt_text): 'The Milky Way glows gold above the Watchman, a tall sandstone mountain summit'
  description_2 (str | None; raw article_overview): '<p>International Dark Sky Week is celebrated every April, and we’re here to help you take your stargazing to the next level by camping out on your public lands or embarking on an overnight backpacking trip. Parks, forests, refuges, and other conservation lands are some of the best places for viewin
  date (str | None; raw time_created): '2025-04-23 15:21:59'
  date_2 (str | None; raw time_changed): '2025-04-23 18:59:35'
  content_type (str | None; raw content_type): 'list'
  field_promote_featured (str | None; raw field_promote_featured): ''
  url (str | None; raw hero_image): 'https://help.recreation.gov/d6b75416478d2a1086d0f4de626d4362.iix'
  url_2 (str | None; raw promotional_image): 'https://help.recreation.gov/30c7d416478d2a1086d0f4de626d4301.iix'
  url_3 (str | None; raw field_list_promotional_image): 'https://help.recreation.gov/30c7d416478d2a1086d0f4de626d4301.iix'
  url_4 (str | None; raw field_location_spotlight_promotional_image): ''
  url_5 (str | None; raw field_journal_promotional_image): ''
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.recreation.gov/', 'mark_ms': 258.62, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}, {'index': 1, 'kind': 'navigate', 'target': 'https://www.recreation.gov/', 'mark_ms': 258.62, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
detail_campgrounds(campground_id: int) -> list[DetailCampgroundsRow]
```
Detail campgrounds from GET /camping/campgrounds/{path_3}.
campground_id: id (path path_3); example '233415'
Returns DetailCampgroundsRow rows:
  title (str | None; raw title): 'Alpine Ridge, Degray Lake - Recreation.gov'
  headings (list | None; raw headings): ['Alpine Ridge', 'ALPINE RIDGE', 'Overview', 'Facilities', 'Natural Features', 'Recreation', 'Nearby Attractions', 'Important Notices', 'Available Activities', 'Directions', 'Contact Information', 'Rental Options', 'Available Campsites', 'Photo Gallery', 'Camp, RV, and Explore Outdoors', 'Get to Kno
  links (list | None; raw links): [{'text': 'Degray Lake', 'href': 'https://www.recreation.gov/gateways/149'}, {'text': 'click here.', 'href': 'http://www.photographyoptions.net/images/usace/degray/index.html'}, {'text': 'Dontmovefirewood.org', 'href': 'http://www.dontmovefirewood.org/'}, {'text': 'Rules and Regulations', 'href': 'h
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Part of Degray Lake', 'Check-Out time is 1:00 pm and Check-In time is 3:00 pm.', 'During the Non-Peak season certain campsites and loops will be closed. Reservations longer than 14 days will require an approved extension. Extensions can be obtained from a ranger, or the information board located a
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_campsites_2(agg: str, filter: str, size: int) -> list[SearchCampsites2Row]
```
Search campsites from GET /api/search/campsites?agg={agg}&fq={fq}&size={size}.
agg: query (query agg); example 'type'
filter: filter (query fq); example 'asset_id:233415'
size: size (query size); example '0'
Returns SearchCampsites2Row rows:
  accessible (str | None; raw accessible): 'false'
  aggregate_cell_coverage (float | None; raw aggregate_cell_coverage): 3
  id (str | None; raw asset_id): '233415'
  asset_name (str | None; raw asset_name): 'ALPINE RIDGE'
  asset_type (str | None; raw asset_type): 'Campground'
  attributes (list | None; raw attributes): [{'attribute_category': 'site_details', 'attribute_id': 0, 'attribute_name': 'Condition Rating', 'attribute_value': 'Good'}, {'attribute_category': 'site_details', 'attribute_id': 11, 'attribute_name': 'Checkin Time', 'attribute_value': '3:00 PM'}, {'attribute_category': 'site_details', 'attribute_i
  rating (float | None; raw average_rating): 5
  id_2 (str | None; raw campsite_id): '32515'
  campsite_reserve_type (str | None; raw campsite_reserve_type): 'Site-Specific'
  campsite_status (str | None; raw campsite_status): 'Open'
  city (str | None; raw city): 'Amity'
  country_code (str | None; raw country_code): 'United States'
  fee_templates_Off_Peak (str | None; raw fee_templates.Off Peak): 'Off PeakSTANDARD ELECTRIC'
  price (str | None; raw fee_templates.Peak): 'PeakSTANDARD ELECTRIC'
  fee_templates_Transition (str | None; raw fee_templates.Transition): 'TransitionSTANDARD ELECTRIC'
  fee_templates_Walk_In (str | None; raw fee_templates.Walk In): 'Walk InSTANDARD ELECTRIC'
  latitude (str | None; raw latitude): '34.25968600000000'
  longitude (str | None; raw longitude): '-93.23197200000000'
  loop (str | None; raw loop): 'ALPINE RIDGE '
  title (str | None; raw name): '01'
  notices (list | None; raw notices): [{'text': 'All sites Max Amps 50 - 20 feet to electricity.', 'type': 'warning'}]
  count (int | None; raw number_of_ratings): 2
  id_3 (str | None; raw org_id): '130'
  org_name (str | None; raw org_name): 'US Army Corps of Engineers'
  id_4 (str | None; raw parent_asset_id): '233415'
  parent_asset_name (str | None; raw parent_asset_name): 'ALPINE RIDGE'
  id_5 (str | None; raw parent_asset_type): 'campground'
  permitted_equipment (list | None; raw permitted_equipment): [{'equipment_name': 'Tent', 'max_length': 47}, {'equipment_name': 'RV', 'max_length': 47}, {'equipment_name': 'Trailer', 'max_length': 47}]
  url (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2019/02/11/22/14/32515_b97f82d9-36b4-4d15-a43b-123c07fed4c1_700.webp'
  price_2 (int | None; raw price_range.amount_max): 24
  price_3 (int | None; raw price_range.amount_min): 24
  price_4 (str | None; raw price_range.per_unit): 'night'
  price_5 (list | None; raw rates): [{'end_date': '2020-09-30T00:00:00Z', 'prices': [{'amount': 24, 'attribute': 'PeakSTANDARD ELECTRIC'}], 'rate_map': {'PeakSTANDARD ELECTRIC': {'group_fees': None, 'single_amount_fees': {'deposit': 0, 'holiday': 0, 'per_night': 24, 'per_person': 0, 'weekend': 0}}, 'PeakSTANDARD ELECTRICu18-00p0-00w0-
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Arkansas'
  type (str | None; raw type): 'STANDARD ELECTRIC'
  type_of_use (str | None; raw type_of_use): 'Overnight'
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_public(page: int, parent_location_id: int, parent_location_type: str, filter: str, sort: str, page_: str) -> list[SearchPublicRow]
```
Search public from GET /api/ratingreview/public?page_size={page_size}&parent_location_id={parent_location_id}&parent_location_type={parent_location_type}&rating={rating}&sort_key={sort_key}&start_key={start_key}.
page: page (query page_size); example '10'
parent_location_id: query (query parent_location_id); example '233415'
parent_location_type: query (query parent_location_type); example 'Campground'
filter: filter (query rating); example ''
sort: sort (query sort_key); example 'MOST_RECENT'
page_: page (query start_key); example ''
Returns SearchPublicRow rows:
  description (str | None; raw accessibility_comment): 'Good lil drive in ...but it is peaceful'
  rating (int | None; raw accessibility_rating): 3
  rating_2 (list | None; raw cell_coverage_ratings): [{'carrier': 'Verizon', 'rating': 3}]
  date (str | None; raw created_at): '2026-10-29T00:06:01.207629184Z'
  first_name (str | None; raw first_name): 'Scott'
  count (int | None; raw helpful_votes_count): 0
  id (str | None; raw id): 'c72fe885-2eb5-487c-9502-29cfdf50fda6'
  last_initial (str | None; raw last_initial): 'N'
  description_2 (str | None; raw location_description): '28, ALPINE RIDGE ( STANDARD ELECTRIC )'
  id_2 (str | None; raw location_id): '32189'
  title (str | None; raw location_name): 'ALPINE RIDGE'
  location_type (str | None; raw location_type): 'Campsite'
  moderator_approved (bool | None; raw moderator_approved): False
  count_2 (int | None; raw not_helpful_votes_count): 0
  id_3 (str | None; raw parent_location_id): '233415'
  parent_location_type (str | None; raw parent_location_type): 'Campground'
  rating_3 (int | None; raw rating): 5
  id_4 (str | None; raw reservation_info.campsite_id): '32189'
  date_2 (str | None; raw reservation_info.end_date): '2026-10-22T00:00:00Z'
  description_3 (str | None; raw reservation_info.facility_description): '28, ALPINE RIDGE ( STANDARD ELECTRIC )'
  title_2 (str | None; raw reservation_info.facility_name): 'ALPINE RIDGE'
  url (str | None; raw reservation_info.image_url): 'https://cdn.recreation.gov/public/2020/10/23/14/02/233415_db403de5-03a1-42c6-9935-74d4b2b708bd_700.webp'
  reservation_info_product_category (str | None; raw reservation_info.product_category): 'STANDARD ELECTRIC'
  description_4 (str | None; raw reservation_info.product_description): '28'
  title_3 (str | None; raw reservation_info.product_name): 'ALPINE RIDGE '
  reservation_info_rec_area_name (str | None; raw reservation_info.rec_area_name): 'USACE'
  date_3 (str | None; raw reservation_info.start_date): '2026-10-15T00:00:00Z'
  description_5 (str | None; raw review): 'Love this campground....the host is awesome. Part reason we only campground here'
Observed UI action: [{'kind': 'click', 'target': 'DIV Ratings & Reviews', 'page_url': 'https://www.recreation.gov/camping/campgrounds/233415', 'index': 25, 'mark_ms': 32050.16, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}, {'kind': 'click', 'target': 'BUTTON 5\n\xa0 stars', 'page_url': 'https://www.recreation.gov/camping/campgrounds/233415?tab=ratings', 'index': 26, 'mark_ms': 37275.9, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}, {'kind': 'click', 'target': 'BUTTON Remove Filter', 'page_url': 'https://www.recreation.gov/camping/campgrounds/233415?tab=ratings', 'index': 27, 'mark_ms': 70002.47, 'target_id

```python
detail_campgrounds_2(campground_id: int) -> list[DetailCampgrounds2Row]
```
Detail campgrounds from GET /api/camps/campgrounds/{path_4}.
campground_id: id (path path_4); example '233415'
Returns DetailCampgrounds2Row rows:
  id (str | None; raw link_id): 'r1scgl461f0b34-f75d-4fb7-b6f6-20e3eec1d7fb'
  link_type (str | None; raw link_type): 'Other'
  description (str | None; raw description): 'Arkansas State Tourism'
  title (str | None; raw title): 'Arkansas State Tourism'
  url (str | None; raw url): 'http://www.arkansas.com'
  is_deactivated (bool | None; raw is_deactivated): False
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 20462.4, 'target_id': '486A75AAD1D9EBFD16E2D66C80B0BBA2'}, {'index': 23, 'kind': 'navigate', 'target': 'https://www.recreation.gov/camping/campgrounds/233415', 'mark_ms': 25495.74, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_campgrounds(q: str) -> list[SearchCampgroundsRow]
```
Search campgrounds from GET /search?q={q}.
q: query (query q); example 'Alpine Ridge'
Returns SearchCampgroundsRow rows:
  title (str | None; raw title): '700+ Search Results for "Alpine Ridge" - Book Online'
  headings (list | None; raw headings): ['Search Results near ALPINE RIDGE, Amity, Arkansas', 'Alpine Ridge', 'Ouachita National Forest', 'Hot Springs National Park', 'Arlie Moore', 'Arlie Moore Day Use', 'Caddo Drive', 'Caddo Drive Day Use', 'Edgewood', 'Oak Bower Group Use Area', 'Shouse Ford', 'Iron Mountain', 'Highway 7 Recreation Are
  links (list | None; raw links): [{'text': 'Alpine Ridge', 'href': 'https://www.recreation.gov/camping/campgrounds/233415'}, {'text': 'Ouachita National Forest', 'href': 'https://www.recreation.gov/gateways/1037'}, {'text': 'Hot Springs National Park', 'href': 'https://www.recreation.gov/gateways/2760'}, {'text': 'Arlie Moore', 'hr
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['Alpine Ridge Degray Lake Near Amity, Arkansas', 'Degray Lake', 'Near Amity, Arkansas', 'Ouachita National Forest USDA Forest Service Near Hot Springs, Arkansas', 'USDA Forest Service', 'Near Hot Springs, Arkansas', 'Hot Springs National Park National Park Service Near Hot Springs, Arkansas', 'Nati
Observed UI action: [{'index': 17, 'kind': 'navigate', 'target': 'https://www.recreation.gov/search?q=Alpine%20Ridge', 'mark_ms': 12590.81, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_results_2(filter: str, filter_: list, filter__: bool, filter___: bool, filter____: bool, lat: float, filter_____: float, filter______: str, filter_______: int, size: int, sort: str, page: int, filter________: str) -> list[SearchResults2Row]
```
Search results from GET /api/search?end_date={end_date}&fq={fq}&include_notreservable={include_notreservable}&include_partially_available={include_partially_available}&include_unavailable={include_unavailable}&lat={lat}&lng={lng}&location={location}&radius={radius}&size={size}&sort={sort}&start={start}&start_date={start_date}.
filter: filter (query end_date); example '2026-11-08T00:00:00.000Z'
filter_: filter (query fq); example ['campsite_type_of_use:Overnight', 'campsite_type_of_use:na', 'entity_type:campground']
filter__: filter (query include_notreservable); example 'false'
filter___: filter (query include_partially_available); example 'false'
filter____: filter (query include_unavailable); example 'false'
lat: query (query lat); example '38.0321'
filter_____: filter (query lng); example '-78.489'
filter______: filter (query location); example 'Charlottesville, Virginia'
filter_______: filter (query radius); example '2000'
size: size (query size); example '10'
sort: sort (query sort); example 'available'
page: page (query start); example '0'
filter________: filter (query start_date); example '2026-11-06T00:00:00.000Z'
Returns SearchResults2Row rows:
  activities (list | None; raw activities): [{'activity_description': '', 'activity_fee_description': '', 'activity_id': 0, 'activity_name': 'Fishing'}, {'activity_description': '', 'activity_fee_description': '', 'activity_id': 0, 'activity_name': 'Photography'}, {'activity_description': '', 'activity_fee_description': '', 'activity_id': 0, 
  addresses (list | None; raw addresses): [{'address_type': 'Mailing', 'city': 'Triangle', 'country_code': '', 'postal_code': '22172', 'state_code': 'VA', 'street_address1': '18100 Park Headquarters Rd.', 'street_address2': '', 'street_address3': ''}, {'address_type': 'Physical', 'city': '', 'country_code': '', 'postal_code': '', 'state_cod
  aggregate_cell_coverage (float | None; raw aggregate_cell_coverage): 2.555555635028415
  availability (str | None; raw availability): 'available'
  count (int | None; raw availability_counts.available): 8
  date (list | None; raw available_dates): [{'end_date': '2026-11-08T00:00:00Z', 'start_date': '2026-11-06T00:00:00Z'}]
  rating (float | None; raw average_rating): 4.368421
  campsite_reserve_type (list | None; raw campsite_reserve_type): ['Site-Specific']
  campsite_type_of_use (list | None; raw campsite_type_of_use): ['Overnight']
  count_2 (str | None; raw campsites_count): '8'
  city (str | None; raw city): 'Triangle'
  country_code (str | None; raw country_code): 'United States'
  description (str | None; raw description): "Looking for some peace and quiet? Want to get back to nature, listen to the sounds of the nocturnal world, or simplify your life? Then come experience primitive camping at Prince William Forest Park’s Chopawamsic Backcountry Area.  Chopawamsic (chop-uh-WAHM-zik), Algonquian for “small, divided rive
  description_2 (str | None; raw directions): '<p><strong>To get to the backcountry area:</strong>  </p><p>From the park entrance, follow Rt. 619 or Joplin Road for around 2 miles north past the American Legion sign. Almost immediately after you pass mile marker 22, the entrance to the backcountry area is the first left at the top of a slight h
  distance (str | None; raw distance): '111.12'
  id (str | None; raw entity_id): '259170'
  entity_type (str | None; raw entity_type): 'campground'
  date_2 (str | None; raw go_live_date): '2018-09-30T00:00:00Z'
  has_lottery (bool | None; raw has_lottery): False
  description_3 (str | None; raw html_description): "Looking for some peace and quiet? Want to get back to nature, listen to the sounds of the nocturnal world, or simplify your life? Then come experience primitive camping at Prince William Forest Park’s Chopawamsic Backcountry Area.  Chopawamsic (chop-uh-WAHM-zik), Algonquian for “small, divided rive
  id_2 (str | None; raw id): '259170_asset'
  latitude (str | None; raw latitude): '38.55876100000000'
  url (list | None; raw links): [{'description': 'Chopawamsic Backcountry Area Information', 'link_type': '', 'title': 'Chopawamsic Backcountry Area Information', 'url': 'https://www.nps.gov/prwi/planyourvisit/backcountrycamping.htm'}]
  longitude (str | None; raw longitude): '-77.40691000000000'
  name (str | None; raw name): 'Chopawamsic Backcountry Camping Permits'
  description_4 (list | None; raw notices): [{'text': '<p><strong>Open fires such as campfires are strictly prohibited. </strong>All cooking must be done on camp stoves.</p>\n', 'type': 'warning'}, {'text': '<p><strong>Pets are prohibited</strong> in the Chopawamsic Backcountry Area to preserve a wilder experience, without the impact of domes
  rating_2 (int | None; raw number_of_ratings): 19
  url_2 (str | None; raw official_site_url): 'https://www.nps.gov/prwi/planyourvisit/backcountrycamping.htm'
  id_3 (str | None; raw org_id): '128'
  org_name (str | None; raw org_name): 'National Park Service'
  id_4 (str | None; raw parent_id): '2896'
  title (str | None; raw parent_name): 'Prince William Forest Park'
  parent_type (str | None; raw parent_type): 'recarea'
  url_3 (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2022/09/21/16/36/259170_f68d791f-0577-46e0-a6b6-4b6627455319_700.webp'
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Virginia'
  time_zone (str | None; raw time_zone): 'America/New_York'
  type (str | None; raw type): 'ITINERARY_SINGLE'
  count_3 (int | None; raw accessible_campsites_count): None
  count_4 (int | None; raw campsite_accessible): None
  campsite_equipment_name (list | None; raw campsite_equipment_name): None
  campsite_max_vehicle_length (int | None; raw campsite_max_vehicle_length): None
  price (int | None; raw price_range.amount_max): None
  price_2 (int | None; raw price_range.amount_min): None
  price_3 (str | None; raw price_range.per_unit): None
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.recreation.gov/', 'mark_ms': 258.62, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]

```python
search_geo_2(filter: str, lat: float, lng: float, location: str, radius: int, size: int, sort: str) -> list[SearchGeo2Row]
```
Search geo from GET /api/search/geo?fq={fq}&lat={lat}&lng={lng}&location={location}&radius={radius}&size={size}&sort={sort}.
filter: filter (query fq); example '-entity_type:(tour OR timedentry_tour)'
lat: query (query lat); example '38.0321'
lng: query (query lng); example '-78.489'
location: query (query location); example 'Charlottesville, Virginia'
radius: query (query radius); example '140'
size: size (query size); example '400'
sort: sort (query sort); example 'score'
Returns SearchGeo2Row rows:
  count (str | None; raw campgrounds_count): '4'
  campsite_type_of_use (list | None; raw campsite_type_of_use): ['na']
  city (str | None; raw city): 'Elkton'
  country_code (str | None; raw country_code): 'United States'
  description (str | None; raw description): 'Just 75 miles from the bustle of Washington, DC, Shenandoah National Park is a land bursting with cascading waterfalls, spectacular vistas, fields of wildflowers, and quiet wooded hollows. With over 200,000 acres of protected lands that are haven to '
  distance (str | None; raw distance): '51.21'
  id (str | None; raw entity_id): '2933'
  entity_type (str | None; raw entity_type): 'recarea'
  date (str | None; raw go_live_date): '2018-09-30T00:00:00Z'
  has_lottery (bool | None; raw has_lottery): False
  id_2 (str | None; raw id): '2933_asset'
  latitude (str | None; raw latitude): '38.49236600000000'
  longitude (str | None; raw longitude): '-78.46907700000000'
  title (str | None; raw name): 'Shenandoah National Park'
  id_3 (str | None; raw org_id): '128'
  org_name (str | None; raw org_name): 'National Park Service'
  id_4 (str | None; raw park_pass_facility_id): '74293'
  count_2 (str | None; raw permits_count): '1'
  url (str | None; raw preview_image_url): 'https://cdn.recreation.gov/public/2026/09/08/19/22/2933_6cd7a60c-f837-400b-8199-cc65f3298587_1440.jpeg'
  reservable (bool | None; raw reservable): True
  state_code (str | None; raw state_code): 'Virginia'
  count_3 (str | None; raw ticket_facilities_count): '2'
  type (str | None; raw type): 'Rec Area'
  aggregate_cell_coverage (float | None; raw aggregate_cell_coverage): None
  rating (float | None; raw average_rating): None
  rating_2 (int | None; raw number_of_ratings): None
  id_5 (str | None; raw parent_id): None
  parent_name (str | None; raw parent_name): None
  count_4 (str | None; raw tours_count): None
  count_5 (int | None; raw accessible_campsites_count): None
  count_6 (int | None; raw campsite_accessible): None
  campsite_reserve_type (list | None; raw campsite_reserve_type): None
  count_7 (str | None; raw campsites_count): None
  price (int | None; raw price_range.amount_max): None
  price_2 (int | None; raw price_range.amount_min): None
  price_3 (str | None; raw price_range.per_unit): None
  count_8 (str | None; raw treepermits_count): None
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.recreation.gov/', 'mark_ms': 258.62, 'target_id': 'F1DFAB51A15CE21BD80FA1A9E649096D'}]
