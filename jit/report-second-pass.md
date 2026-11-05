# Compiler second-pass quality report

One task-driven capture per site, not a repeated UI/jit-warm benchmark. A yes requires a hand check plus an executed SDK-only call sequence whose recorded responses contain the requested information. Planner success is reported separately and is not proof.

**Answerable: 8/12. SSR endpoints: 24. Newly eligible external-origin SDK functions: 16.**

| Site | Requests | Endpoints | Data | SDK functions | SSR | External | Answerable |
|---|---:|---:|---:|---:|---:|---:|---|
| www.qatarairways.com | 695 | 291 | 23 | 7 | 3 | 0 | yes |
| cookpad.com | 153 | 38 | 3 | 2 | 2 | 0 | yes |
| umich.edu | 321 | 140 | 7 | 3 | 3 | 2 | yes |
| www.google.com | 177 | 53 | 1 | 0 | 0 | 0 | no |
| www.stubhub.com | 484 | 84 | 5 | 2 | 2 | 0 | no |
| www.theweathernetwork.com | 526 | 215 | 14 | 11 | 2 | 9 | yes |
| www.mayoclinic.org | 359 | 121 | 4 | 3 | 3 | 0 | yes |
| www.recreation.gov | 590 | 107 | 19 | 16 | 3 | 1 | no |
| www.thumbtack.com | 297 | 108 | 4 | 3 | 2 | 1 | yes |
| www.accuweather.com | 229 | 96 | 4 | 4 | 2 | 0 | yes |
| www.healthgrades.com | 302 | 93 | 8 | 5 | 0 | 3 | yes |
| www.bestbuy.com | 955 | 144 | 9 | 7 | 2 | 0 | no |

## First pass (generic collection; unchanged comparison)

| Site | Requests | Endpoints | Data | SDK functions | Answerable |
|---|---:|---:|---:|---:|---|
| www.qatarairways.com | 254 | 185 | 3 | 1 | no |
| cookpad.com | 183 | 45 | 7 | 6 | yes |
| umich.edu | 148 | 86 | 5 | 2 | no |
| www.google.com | 283 | 56 | 3 | 1 | no |
| www.stubhub.com | 537 | 90 | 6 | 3 | no |
| www.theweathernetwork.com | 525 | 230 | 21 | 2 | no |
| www.mayoclinic.org | 273 | 55 | 5 | 1 | no |
| www.recreation.gov | 261 | 77 | 11 | 5 | no |
| www.thumbtack.com | 130 | 71 | 2 | 1 | no |
| www.accuweather.com | 290 | 155 | 2 | 2 | yes |
| www.healthgrades.com | 543 | 155 | 9 | 1 | no |
| www.bestbuy.com | 1470 | 268 | 16 | 8 | no |

## Validation and remaining limits

Replay: 63/63 emitted functions returned schema-valid rows. Exact yes-case proof calls are checked against their request sequence IDs and required text.

Replay failures: none.

The policy admits only origins recorded in the task traffic. Live cross-origin CORS/header replay has not been proven by offline replay. HTML lifting requires the host `lift_html` function; Rust interpreter integration remains separate. Cursor/growing-size helpers are emitted only for observed transitions; a single size value does not prove a pagination protocol.

Commands:
```sh
cargo build --release -p webjit
uv run --project jit jit collect-tasks --tasks bench/omw-easy.json --out bench/results/recordings --binary target/release/webjit
uv run --project jit jit compile bench/results/recordings --out bench/results/atlas
uv run --project jit python -m unittest discover -s jit/tests -v
uv run --project jit jit report
git diff --check
```

Decisions cumulative across both passes: 461 calls, median 1.075s, estimated $3.227248. Standard input/cache pricing, output free; no regional premium assumed. All exact exchanges and failed calls retained.

## www.qatarairways.com

Task: Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways.

Hand check: **yes** — The planner exhausted its call budget, but the recorded allowance HTML contains the complete Economy fare table. The SDK lift preserves Lite/Classic/Convenience/Comfort checked allowances of 20/25/30/35 kg on weight-concept routes, plus the separate 23 kg piece allowances for Africa/Americas and 7 kg carry-on rule. The table is evidence from the recording, not a current booking-specific quote.

Collection: planner success=False, timeout=False, 21 attached targets, 35 action markers. Recorder diagnostic count: 19.

Newly eligible origins: none.

SDK signatures:
```python
detail_e_29845a343269(iid: str) -> list[Row_e_29845a343269]
detail_e_6b71d8aae379(path_2: str) -> list[Row_e_6b71d8aae379]
list_e_98d163130578(path_3: str) -> list[Row_e_98d163130578]
list_e_9b7747df71d2() -> list[Row_e_9b7747df71d2]
detail_e_9b91c73a3a9a(city: str, countryCode: str, defaultOfficeId: str) -> list[Row_e_9b91c73a3a9a]
list_e_de509cc58882() -> list[Row_e_de509cc58882]
detail_e_e1755a27e3c2() -> list[Row_e_e1755a27e3c2]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = detail_e_e1755a27e3c2()
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.qatarairways.com/proof.json`):
```json
[
  {
    "endpoint": "e_e1755a27e3c2",
    "request_seq": 566,
    "url": "https://www.qatarairways.com/en-us/baggage/allowance.html",
    "rows": [
      {
        "title": "Baggage allowance for flights | Qatar Airways",
        "headings": [
          "Checked and carry-on baggage allowance",
          "Checked and carry-on baggage allowance",
          "Checked and carry-on baggage allowance"
        ],
        "links": [
          {
            "text": "here",
            "href": "https://booking.qatarairways.com/nsp/views/retrievePnr.xhtml"
          },
          {
            "text": "additional baggage allowance",
            "href": "https://www.qatarairways.com/en/Privilege-Club/membership-tiers.html"
          },
          {
            "text": "Do you need to bring more?",
            "href": "https://www.qatarairways.com/en-us/baggage/excess.html"
          }
        ],
        "tables": [
          [
            [
              "",
              "Economy Lite",
              "Economy Classic"
            ],
            [
              "Carry-on baggage",
              "1 piece up to 7kg (15lb)^",
              "1 piece up to 7kg (15lb)^"
            ],
            [
              "Checked baggage (flights to/from Africa or the Americas)",
              "1 piece up to 23kg (50lb)",
              "2 pieces up to 23kg (50lb) each"
            ]
          ],
          [
            [
              "",
              "Business Lite",
              "Business Classic"
            ],
            [
              "Carry-on baggage",
              "2 pieces up to 15kg (33lb) total^",
              "2 pieces up to 15kg (33lb) total^"
            ],
            [
              "Checked baggage (flights to/from Africa or the Americas)",
              "2 pieces up to 32kg (70lb) each",
              "2 pieces up to 32kg (70lb) each"
            ]
          ],
          [
            [
              "",
              "First Elite"
            ],
            [
              "Carry-on baggage",
              "2 pieces up to 15kg (33lb) total"
            ],
            [
              "Checked baggage (flights to/from Africa or the Americas)",
              "2 pieces up to 32kg (70lb) each"
            ]
          ]
        ],
        "text_blocks": [
          "Checked baggage is included on all Qatar Airways flights. The number and weight of baggage pieces you can carry on your journey with Qatar Airways varies according to the route and cabin class booked.",
          "Already booked your trip? You can view your baggage allowance (including membership benefits) here . Silver, Gold and Platinum Privilege Club members, as well as one world® Emerald, Sapphire and Ruby members are eligible to enjoy additional baggage allowance based on their membership tier and route.",
          "Save when you purchase extra baggage allowance on qatarairways.com or our mobile app before your trip."
        ]
      }
    ]
  }
]
```

## cookpad.com

Task: Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts.

Hand check: **yes** — The actual without-nuts search yields recipe headings, ingredient text and recipe links. The lifted page includes Vegan Gluten free Chocolate Chip Cookie with vegetable margarine, banana compote, brown sugar, gluten-free yeast, rice flour and chocolate chips. This supports browsing the requested recipes; it is not an ingredient cross-contamination assessment.

Collection: planner success=True, timeout=False, 4 attached targets, 5 action markers. Recorder diagnostic count: 2.

Newly eligible origins: none.

SDK signatures:
```python
list_e_843e928341c9() -> list[Row_e_843e928341c9]
search_e_f1d036c9d0a5(event: str, position: int, ref: str) -> list[Row_e_f1d036c9d0a5]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = search_e_f1d036c9d0a5(event='search.trending_keywords', position=1, ref='search_top')
```

Proof rows (excerpt; complete rows in `bench/results/atlas/cookpad.com/proof.json`):
```json
[
  {
    "endpoint": "e_f1d036c9d0a5",
    "request_seq": 94,
    "url": "https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts?event=search.trending_keywords&position=1&ref=search_top",
    "rows": [
      {
        "title": "Gluten Free Chocolate Chip Cookies Without Nuts Home Recipes - Cookpad",
        "headings": [
          "Gluten Free & Vegan Chocolate Chip Cookies",
          "Cookie Dough Bars GF",
          "Blueberry White Chocolate Cookies GF"
        ],
        "links": [
          {
            "text": "New",
            "href": "https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts"
          },
          {
            "text": "Ranking",
            "href": "https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies%20without%20nuts?order=popularity"
          },
          {
            "text": "Gluten Free & Vegan Chocolate Chip Cookies",
            "href": "https://cookpad.com/eng/recipes/25497039"
          }
        ],
        "tables": [],
        "text_blocks": [
          "New",
          "Ranking",
          "Gluten Free & Vegan Chocolate Chip Cookies Save this recipe to come back to it later. + 2 TBSP oat flour • + 2 TBSP brown rice flour • + 2 TBSP tapioca starch • cane sugar • brown sugar • chocolate chips • ground golden flaxseeds • baking powder • baking soda • sea salt • xanthan gum • cream of tartar • Whitney | Sprinkle&Spice Save this recipe to come back to it later."
        ]
      }
    ]
  }
]
```

## umich.edu

Task: Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn.

Hand check: **yes** — The newly eligible umdearborn.edu giving endpoint returns Give Now with the UM-Dearborn-specific giving.umich.edu link, plus Ways to Give. No donation is submitted.

Collection: planner success=True, timeout=False, 3 attached targets, 7 action markers. Recorder diagnostic count: 1.

Newly eligible origins: https://umdearborn.edu.

SDK signatures:
```python
other_e_29caa3c6b43e() -> list[Row_e_29caa3c6b43e]
other_e_a424c50645ab() -> list[Row_e_a424c50645ab]
detail_e_d7841b692513() -> list[Row_e_d7841b692513]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = detail_e_d7841b692513()
```

Proof rows (excerpt; complete rows in `bench/results/atlas/umich.edu/proof.json`):
```json
[
  {
    "endpoint": "e_d7841b692513",
    "request_seq": 211,
    "url": "https://umdearborn.edu/giving",
    "rows": [
      {
        "title": "Giving | University of Michigan-Dearborn",
        "headings": [
          "Support Dreams in Practice",
          "Building What's Next",
          "Look to Michigan Campaign"
        ],
        "links": [
          {
            "text": "Give Now",
            "href": "https://giving.umich.edu/um/make-a-gift#!um%2Ddearborn"
          },
          {
            "text": "Ways to Give",
            "href": "https://umdearborn.edu/giving/ways-give"
          },
          {
            "text": "Find Out More",
            "href": "https://umdearborn.edu/look-michigan"
          }
        ],
        "tables": [],
        "text_blocks": [
          "We conduct university business both in-person and virtually. Our office hours are Monday through Friday, 8:00 a.m. to 5:00 p.m. Feel free to connect directly with a member of our team.",
          "Support Dreams in Practice Give Now Building What's Next The future is being built today at the University of Michigan-Dearborn. Through the Look to Michigan campaign, your generosity fuels scholarships, hands-on learning, and life-changing opportunities that prepare students to lead and create lasting impact across Michigan and beyond. Ways to Give Look to Michigan Campaign The University of Michigan-Dearborn embarks on its most ambitious campaign to date: Look to Michigan. Find Out More Why Give? Discover the Impact of Giving. Annual Giving Give Every Year. Be a Victor Every Day. Planned Giving Create Your Legacy at University of Michigan-Dearborn. Corporate and Foundation Relations Building partnerships. Creating opportunities. How to Reach Us We conduct university business both in-person and virtually. Our office hours are Monday through Friday, 8:00 a.m. to 5:00 p.m. Feel free to connect directly with a member of our team. 1040 - Daniel Little Building 4901 Evergreen Road Dearborn, MI 48128 View on Map Phone: 313-593-5130 [email protected]"
        ]
      }
    ]
  }
]
```

## www.google.com

Task: Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin.

Hand check: **no** — The planner opens Bitcoin's five-day chart, but its data is delivered through XSSI-prefixed, length-framed batchexecute RPC responses. The compiler's plain JSON parser does not decode this format. The large initial HTML was truncated during this capture and there is no generated SDK carrying the five-day chart series.

Collection: planner success=True, timeout=False, 3 attached targets, 5 action markers. Recorder diagnostic count: 1.

Newly eligible origins: none.

SDK signatures:
```python

```

Candidate replay rows:
```json
[]
```

## www.stubhub.com

Task: Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one.

Hand check: **no** — The planner selects Absinthe, but the recorded Absinthe HTML is a client-rendered shell: its lifted main landmark has no event rows. The generated endpoints do not supply the Las Vegas theatre inventory and selected-event details together. The planner's answer alone is not counted.

Collection: planner success=True, timeout=False, 4 attached targets, 22 action markers. Recorder diagnostic count: 2.

Newly eligible origins: none.

SDK signatures:
```python
detail_e_637526643cb3(path_3: int) -> list[Row_e_637526643cb3]
other_e_a42a15a90d93() -> list[Row_e_a42a15a90d93]
```

Candidate replay rows:
```json
[
  {
    "id": "e_637526643cb3",
    "function": "detail_e_637526643cb3",
    "origin": "https://www.stubhub.com",
    "template": "/absinthe-tickets/grouping/{path_3}",
    "semantics": "detail",
    "response_format": "html-lift",
    "arguments": [
      405121
    ],
    "row_count": 1,
    "rows": [
      {
        "title": "Absinthe Tickets - StubHub",
        "headings": [],
        "links": [],
        "tables": [],
        "text_blocks": []
      }
    ],
    "ok": true
  }
]
```

## www.theweathernetwork.com

Task: Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta.

Hand check: **yes** — The formerly excluded weatherapi.pelmorex.com observation endpoint returns Calgary coordinates 51.028,-114.05, wind speed 11 km/h, east direction and gust 17 km/h. These values are from the recording. The same-origin HTML shell alone did not contain the wind observation.

Collection: planner success=True, timeout=False, 33 attached targets, 34 action markers. Recorder diagnostic count: 31.

Newly eligible origins: https://cdn.jwplayer.com, https://contentapi.twnmm.com, https://trust.bitsighttech.com, https://weatherapi.pelmorex.com.

SDK signatures:
```python
list_e_04b62e29e053() -> list[Row_e_04b62e29e053]
list_e_104f30de8310(count: int, lat: float, locale: str, long: float, unit: str) -> list[Row_e_104f30de8310]
detail_e_516539034036(lat: float, locale: str, long: float, unit: str) -> list[Row_e_516539034036]
list_e_757fbb07ac54() -> list[Row_e_757fbb07ac54]
list_e_813d8e883ab1(lat: float, locale: str, long: float, month: int, unit: str, year: int) -> list[Row_e_813d8e883ab1]
detail_e_872e8038e080(path_2: str) -> list[Row_e_872e8038e080]
detail_e_b7ceea6af284(lat: float, locale: str, long: float) -> list[Row_e_b7ceea6af284]
list_e_bbe9baed6749() -> list[Row_e_bbe9baed6749]
list_e_ce6a583e3dd6(count: int, lat: float, locale: str, long: float, offset: int, unit: str) -> list[Row_e_ce6a583e3dd6]
detail_e_cf57a686d5d4() -> list[Row_e_cf57a686d5d4]
detail_e_d6035b1cbaff(lat: float, locale: str, long: float, unit: str) -> list[Row_e_d6035b1cbaff]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = detail_e_d6035b1cbaff(lat=51.028, locale='en-CA', long=-114.05, unit='metric')
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.theweathernetwork.com/proof.json`):
```json
[
  {
    "endpoint": "e_d6035b1cbaff",
    "request_seq": 313,
    "url": "https://weatherapi.pelmorex.com/api/v1/observation?locale=en-CA&lat=51.028&long=-114.05&unit=metric",
    "rows": [
      {
        "date": "2026-11-03T11:55",
        "date_2": "2026-11-03T17:55",
        "observation_weatherCode_value": "-SCT",
        "observation_weatherCode_icon": 1,
        "description": "Clear",
        "observation_weatherCode_bgimage": "clearday",
        "observation_weatherCode_overlay": "sunny",
        "observation_temperature": 9,
        "observation_dewPoint": -7,
        "observation_feelsLike": 7,
        "observation_wind_direction": "E",
        "observation_wind_speed": 11,
        "observation_wind_gust": 17,
        "observation_wind_degree": 90,
        "observation_relativeHumidity": 32,
        "observation_pressure_value": 101.9,
        "observation_pressure_trendKey": 2,
        "observation_visibility": 48,
        "observation_ceiling": 9100,
        "url": "https://icons.twnmm.com/wx_icons/v2/",
        "display_unit_temperature": "C",
        "display_unit_dewPoint": "C",
        "display_unit_wind": "km/h",
        "display_unit_relativeHumidity": "%",
        "display_unit_pressure": "kPa",
        "display_unit_visibility": "km",
        "display_unit_ceiling": "m"
      }
    ]
  }
]
```

## www.mayoclinic.org

Task: Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever?

Hand check: **yes** — The final capture retains a bounded main-content lift of the 1.62 MiB fever page while omitting its oversized raw HTML. The SDK returns the symptoms list and causes section, including chills/shivering, sweating, headache, and viral/bacterial infection. Earlier captures lost or truncated this response and are archived.

Collection: planner success=True, timeout=False, 12 attached targets, 20 action markers. Recorder diagnostic count: 2.

Newly eligible origins: none.

SDK signatures:
```python
search_e_07abcf9e05fd(q: str) -> list[Row_e_07abcf9e05fd]
detail_e_43133c418a91() -> list[Row_e_43133c418a91]
other_e_7c44fa51fd04() -> list[Row_e_7c44fa51fd04]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = detail_e_43133c418a91()
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.mayoclinic.org/proof.json`):
```json
[
  {
    "endpoint": "e_43133c418a91",
    "request_seq": 164,
    "url": "https://www.mayoclinic.org/diseases-conditions/fever/symptoms-causes/syc-20352759",
    "rows": [
      {
        "title": "Fever - Symptoms and causes - Mayo Clinic",
        "headings": [
          "Fever Symptoms and causes",
          "Overview",
          "Symptoms"
        ],
        "links": [
          {
            "text": "Home",
            "href": "https://www.mayoclinic.org/"
          },
          {
            "text": "Diseases & Conditions",
            "href": "https://www.mayoclinic.org/diseases-conditions"
          },
          {
            "text": "Fever",
            "href": "https://www.mayoclinic.org/diseases-conditions/fever/symptoms-causes/syc-20352759"
          }
        ],
        "tables": [],
        "text_blocks": [
          "Home",
          "Diseases & Conditions",
          "Fever"
        ]
      }
    ]
  }
]
```

## www.recreation.gov

Task: Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge.

Hand check: **no** — The review API is captured and supports five-star filtering, but both task attempts fail to select Most Helpful in the native select control (including a 24-call retry). Captured review requests remain sort_key=MOST_RECENT. The recording therefore does not prove the requested most-helpful ordering; replaying a fabricated sort value would not be a valid proof.

Collection: planner success=False, timeout=False, 9 attached targets, 28 action markers. Recorder diagnostic count: 1.

Newly eligible origins: https://help.recreation.gov.

SDK signatures:
```python
list_e_06cc5d029ea3(fq: str, size: int) -> list[Row_e_06cc5d029ea3]
detail_e_16b3f922fbf5(path_5: int, start_date: str) -> list[Row_e_16b3f922fbf5]
other_e_5131069ce08a() -> list[Row_e_5131069ce08a]
detail_e_6aeaeaa3be56(path_5: int) -> list[Row_e_6aeaeaa3be56]
search_e_6b17058e490f(fq: str, include_non_site_specific_campsites: bool, size: int, start: int) -> list[Row_e_6b17058e490f]
search_e_7ddf41a294c9(exact: bool, fq: str, q: str, radius: int, size: int, sort: str, start: int) -> list[Row_e_7ddf41a294c9]
other_e_8229dc002a76(location_id: int, location_type: str) -> list[Row_e_8229dc002a76]
search_e_939caa422eba(fq: str) -> list[Row_e_939caa422eba]
list_e_997f5f3fbd10() -> list[Row_e_997f5f3fbd10]
detail_e_9d6c79003c21(path_3: int) -> list[Row_e_9d6c79003c21]
search_e_a59fed5a6d53(agg: str, fq: str, size: int) -> list[Row_e_a59fed5a6d53]
search_e_a7758fd2ce84(page_size: int, parent_location_id: int, parent_location_type: str, rating: str, sort_key: str, start_key: str) -> list[Row_e_a7758fd2ce84]
detail_e_a7cff560fece(path_4: int) -> list[Row_e_a7cff560fece]
search_e_af0f02ce84b8(q: str) -> list[Row_e_af0f02ce84b8]
search_e_eb4ee10aa70b(end_date: str, fq: list, include_notreservable: bool, include_partially_available: bool, include_unavailable: bool, lat: float, lng: float, location: str, radius: int, size: int, sort: str, start: int, start_date: str) -> list[Row_e_eb4ee10aa70b]
search_e_f6fa7363519b(fq: str, lat: float, lng: float, location: str, radius: int, size: int, sort: str) -> list[Row_e_f6fa7363519b]
```

Candidate replay rows:
```json
[
  {
    "id": "e_06cc5d029ea3",
    "function": "list_e_06cc5d029ea3",
    "origin": "https://www.recreation.gov",
    "template": "/api/search/amenities?fq={fq}&size={size}",
    "semantics": "list",
    "response_format": "json",
    "arguments": [
      "parent_asset_id:233415",
      500
    ],
    "row_count": 4,
    "rows": [
      {
        "category": "sports and rec",
        "id": "23070",
        "entity_type": "amenity",
        "has_lottery": false,
        "id_2": "23070_amenity",
        "latitude": "34.26063000000000",
        "longitude": "-93.22931600000000",
        "name": "Playground",
        "id_3": "233415",
        "parent_name": "ALPINE RIDGE",
        "reservable": false,
        "subcategory": "playground",
        "type": "Playground"
      },
      {
        "category": "bath / shower",
        "id": "25082",
        "entity_type": "amenity",
        "has_lottery": false,
        "id_2": "25082_amenity",
        "latitude": "34.25986800000000",
        "longitude": "-93.22989699999999",
        "name": "Showers",
        "id_3": "233415",
        "parent_name": "ALPINE RIDGE",
        "reservable": false,
        "subcategory": "shower",
        "type": "Showers"
      },
      {
        "category": "bath / shower",
        "id": "25083",
        "entity_type": "amenity",
        "has_lottery": false,
        "id_2": "25083_amenity",
        "latitude": "34.25991500000000",
        "longitude": "-93.23127599999999",
        "name": "Showers",
        "id_3": "233415",
        "parent_name": "ALPINE RIDGE",
        "reservable": false,
        "subcategory": "shower",
        "type": "Showers"
      }
    ],
    "ok": true
  },
  {
    "id": "e_16b3f922fbf5",
    "function": "detail_e_16b3f922fbf5",
    "origin": "https://www.recreation.gov",
    "template": "/api/camps/availability/campground/{path_5}/month?start_date={start_date}",
    "semantics": "detail",
    "response_format": "json",
    "arguments": [
      233415,
      "2026-11-01T00:00:00.000Z"
    ],
    "row_count": 1,
    "rows": [
      {
        "id": "32004",
        "campsites_32004_site": "23",
        "campsites_32004_loop": "ALPINE RIDGE ",
        "campsites_32004_campsite_reserve_type": "Site-Specific",
        "date": "Reserved",
        "date_2": "Reserved",
        "date_3": "Available",
        "date_4": "Available",
        "date_5": "Available",
        "date_6": "Available",
        "date_7": "Available",
        "date_8": "Available",
        "date_9": "Available",
        "date_10": "Available",
        "date_11": "Available",
        "date_12": "Available",
        "date_13": "Available",
        "date_14": "Available",
        "date_15": "Available",
        "date_16": "Available",
        "date_17": "Available",
        "date_18": "Reserved",
        "date_19": "Reserved",
        "date_20": "Reserved",
        "date_21": "Reserved",
        "date_22": "Available",
        "date_23": "Available",
        "date_24": "Available",
        "date_25": "Available",
        "date_26": "Available",
        "date_27": "Reserved",
        "date_28": "Reserved",
        "date_29": "Available",
        "date_30": "Available",
        "count": 0,
        "count_2": 0,
        "date_31": 1,
        "count_3": 1,
        "count_4": 1,
        "count_5": 1,
        "date_32": 1,
        "count_6": 1,
        "count_7": 1,
        "count_8": 1,
        "count_9": 1,
        "count_10": 1,
        "count_11": 1,
        "count_12": 1,
        "count_13": 1,
        "count_14": 1,
        "count_15": 1,
        "count_16": 0,
        "count_17": 0,
        "price": 0,
        "count_18": 0,
        "count_19": 1,
        "count_20": 1,
        "count_21": 1,
        "count_22": 1,
        "count_23": 1,
        "count_24": 0,
        "count_25": 0,
        "count_26": 1,
        "count_27": 1,
        "campsites_32004_campsite_type": "STANDARD ELECTRIC",
        "campsites_32004_type_of_use": "Overnight",
        "campsites_32004_min_num_people": 1,
        "campsites_32004_max_num_people": 8,
        "rating": "Single",
        "campsites_32004_hide_external": false,
        "campsites_32004_campsite_rules": null,
        "campsites_32004_supplemental_camping": null,
        "id_2": "32007",
        "id_3": "31",
        "campsites_32007_loop": "ALPINE RIDGE ",
        "id_4": "Site-Specific",
        "campsites_32007_availabilities_2026_11_01T00_00_00Z": "Not Reservable",
        "date_33": "Not Reservable",
        "date_34": "Available",
        "date_35": "Available",
        "date_36": "Available",
        "date_37": "Available",
        "date_38": "Available",
        "date_39": "Available",
        "date_40": "Available",
        "date_41": "Available",
        "date_42": "Available",
        "date_43": "Available",
        "date_44": "Available",
        "date_45": "Available",
        "date_46": "Available",
        "date_47": "Available",
        "date_48": "Available",
        "date_49": "Available",
        "date_50": "Available",
        "date_51": "Reserved",
        "date_52": "Reserved",
        "date_53": "Reserved",
        "date_54": "Reserved",
        "date_55": "Reserved",
        "campsites_32007_availabilities_2026_11_25T00_00_00Z": "Reserved",
        "date_56": "Reserved",
        "date_57": "Reserved",
        "date_58": "Reserved",
        "date_59": "Available",
        "date_60": "Available",
        "price_2": 1,
        "date_61": 1,
        "count_28": 1,
        "count_29": 1,
        "count_30": 1,
        "count_31": 1,
        "count_32": 1,
        "count_33": 1,
        "count_34": 1,
        "count_35": 1,
        "campsites_32007_quantities_2026_11_11T00_00_00Z": 1,
        "count_36": 1,
        "date_62": 1,
        "campsites_32007_quantities_2026_11_14T00_00_00Z": 1,
        "price_3": 1,
        "count_37": 1,
        "count_38": 1,
        "count_39": 1,
        "count_40": 1,
        "campsites_32007_quantities_2026_11_20T00_00_00Z": 0,
        "count_41": 0,
        "date_63": 0,
        "count_42": 0,
        "date_64": 0,
        "count_43": 0,
        "date_65": 0,
        "count_44": 0,
        "campsites_32007_quantities_2026_11_28T00_00_00Z": 0,
        "campsites_32007_quantities_2026_11_29T00_00_00Z": 1,
        "price_4": 1,
        "campsites_32007_campsite_type": "STANDARD ELECTRIC",
        "campsites_32007_type_of_use": "Overnight",
        "campsites_32007_min_num_people": 1,
        "campsites_32007_max_num_people": 8,
        "rating_2": "Single",
        "campsites_32007_hide_external": false,
        "campsites_32007_campsite_rules": null,
        "campsites_32007_supplemental_camping": null,
        "id_5": "32037",
        "campsites_32037_site": "15",
        "campsites_32037_loop": "ALPINE RIDGE ",
        "id_6": "Site-Specific",
        "date_66": "Closed",
        "date_67": "Closed",
        "date_68": "Closed",
        "date_69": "Closed",
        "campsites_32037_availabilities_2026_11_05T00_00_00Z": "Closed",
        "date_70": "Closed",
        "date_71": "Closed",
        "date_72": "Closed",
        "date_73": "Closed",
        "campsites_32037_availabilities_2026_11_10T00_00_00Z": "Closed",
        "date_74": "Closed",
        "date_75": "Closed",
        "date_76": "Closed",
        "campsites_32037_availabilities_2026_11_14T00_00_00Z": "Closed",
        "date_77": "Closed",
        "date_78": "Closed",
        "date_79": "Closed",
        "date_80": "Closed",
        "date_81": "Closed",
        "date_82": "Closed",
        "date_83": "Closed",
        "date_84": "Closed",
        "date_85": "Closed",
        "date_86": "Closed",
        "date_87": "Closed",
        "date_88": "Closed",
        "date_89": "Closed",
        "date_90": "Closed",
        "date_91": "Closed",
        "date_92": "Closed",
        "price_5": 1,
        "date_93": 1,
        "price_6": 1,
        "date_94": 1,
        "campsites_32037_quantities_2026_11_05T00_00_00Z": 1,
        "count_45": 1,
        "price_7": 1,
        "date_95": 1,
        "campsites_32037_quantities_2026_11_09T00_00_00Z": 1,
        "date_96": 1,
        "count_46": 1,
        "price_8": 1,
        "count_47": 1,
        "price_9": 1,
        "campsites_32037_quantities_2026_11_15T00_00_00Z": 1,
        "price_10": 1,
        "date_97": 1,
        "date_98": 1,
        "date_99": 1,
        "price_11": 1,
        "price_12": 1,
        "price_13": 1,
        "price_14": 1,
        "campsites_32037_quantities_2026_11_24T00_00_00Z": 1,
        "date_100": 1,
        "price_15": 1,
        "date_101": 1,
        "date_102": 1,
        "price_16": 1,
        "price_17": 1,
        "campsites_32037_campsite_type": "STANDARD ELECTRIC",
        "campsites_32037_type_of_use": "Overnight",
        "campsites_32037_min_num_people": 1,
        "campsites_32037_max_num_people": 8,
        "rating_3": "Single",
        "campsites_32037_hide_external": false,
        "campsites_32037_campsite_rules": null,
        "campsites_32037_supplemental_camping": null,
        "id_7": "32057",
        "campsites_32057_site": "42",
        "campsites_32057_loop": "ALPINE RIDGE ",
        "campsites_32057_campsite_reserve_type": "Site-Specific",
        "campsites_32057_availabilities_2026_11_01T00_00_00Z": "Reserved",
        "date_103": "Reserved",
        "date_104": "Reserved",
        "date_105": "Reserved",
        "date_106": "Reserved",
        "date_107": "Reserved",
        "date_108": "Reserved",
        "date_109": "Available",
        "date_110": "Available",
        "date_111": "Available",
        "date_112": "Available",
        "date_113": "Available",
        "date_114": "Available",
        "date_115": "Available",
        "date_116": "Available",
        "date_117": "Reserved",
        "date_118": "Reserved",
        "date_119": "Available",
        "date_120": "Available",
        "date_121": "Available",
        "date_122": "Available",
        "date_123": "Reserved",
        "date_124": "Reserved",
        "date_125": "Reserved",
        "date_126": "Reserved",
        "date_127": "Reserved",
        "date_128": "Available",
        "date_129": "Available",
        "date_130": "Available",
        "date_131": "Available",
        "campsites_32057_quantities_2026_11_01T00_00_00Z": 0,
        "date_132": 0,
        "count_48": 0,
        "date_133": 0,
        "price_18": 0,
        "date_134": 0,
        "date_135": 0,
        "date_136": 1,
        "date_137": 1,
        "date_138": 1,
        "campsites_32057_quantities_2026_11_11T00_00_00Z": 1,
        "date_139": 1,
        "date_140": 1,
        "count_49": 1,
        "date_141": 1,
        "date_142": 0,
        "date_143": 0,
        "date_144": 1,
        "date_145": 1,
        "date_146": 1,
        "price_19": 1,
        "date_147": 0,
        "date_148": 0,
        "date_149": 0,
        "date_150": 0,
        "date_151": 0,
        "date_152": 1,
        "count_50": 1,
        "date_153": 1,
        "date_154": 1,
        "campsites_32057_campsite_type": "STANDARD ELECTRIC",
        "campsites_32057_type_of_use": "Overnight",
        "campsites_32057_min_num_people": 1,
        "campsites_32057_max_num_people": 8,
        "rating_4": "Single",
        "campsites_32057_hide_external": false,
        "campsites_32057_campsite_rules": null,
        "campsites_32057_supplemental_camping": null,
        "id_8": "32068",
        "campsites_32068_site": "07",
        "campsites_32068_loop": "ALPINE RIDGE ",
        "campsites_32068_campsite_reserve_type": "Site-Specific",
        "date_155": "Closed",
        "date_156": "Closed",
        "date_157": "Closed",
        "date_158": "Closed",
        "date_159": "Closed",
        "date_160": "Closed",
        "date_161": "Closed",
        "date_162": "Closed",
        "date_163": "Closed",
        "date_164": "Closed",
        "date_165": "Closed",
        "date_166": "Closed",
        "date_167": "Closed",
        "date_168": "Closed",
        "date_169": "Closed",
        "date_170": "Closed",
        "date_171": "Closed",
        "date_172": "Closed",
        "date_173": "Closed",
        "date_174": "Closed",
        "date_175": "Closed",
        "date_176": "Closed",
        "date_177": "Closed",
        "date_178": "Closed",
        "date_179": "Closed",
        "date_180": "Closed",
        "campsites_32068_availabilities_2026_11_27T00_00_00Z": "Closed",
        "date_181": "Closed",
        "date_182": "Closed",
        "date_183": "Closed",
        "date_184": 1,
        "count_51": 1,
        "count_52": 1,
        "count_53": 1,
        "count_54": 1,
        "date_185": 1,
        "price_20": 1,
        "date_186": 1,
        "price_21": 1,
        "count_55": 1,
        "campsites_32068_quantities_2026_11_11T00_00_00Z": 1,
        "date_187": 1,
        "date_188": 1,
        "count_56": 1,
        "price_22": 1,
        "count_57": 1,
        "date_189": 1,
        "date_190": 1,
        "count_58": 1,
        "date_191": 1,
        "date_192": 1,
        "date_193": 1,
        "date_194": 1,
        "date_195": 1,
        "price_23": 1,
        "count_59": 1,
        "date_196": 1,
        "date_197": 1,
        "campsites_32068_quantities_2026_11_29T00_00_00Z": 1,
        "date_198": 1,
        "campsites_32068_campsite_type": "STANDARD ELECTRIC",
        "campsites_32068_type_of_use": "Overnight",
        "campsites_32068_min_num_people": 1,
        "campsites_32068_max_num_people": 8,
        "rating_5": "Single",
        "campsites_32068_hide_external": false,
        "campsites_32068_campsite_rules": null,
        "campsites_32068_supplemental_camping": null,
        "id_9": "32091",
        "campsites_32091_site": "09",
        "campsites_32091_loop": "ALPINE RIDGE ",
        "id_10": "Site-Specific",
        "date_199": "Closed",
        "date_200": "Closed",
        "date_201": "Closed",
        "date_202": "Closed",
        "campsites_32091_availabilities_2026_11_05T00_00_00Z": "Closed",
        "date_203": "Closed",
        "date_204": "Closed",
        "date_205": "Closed",
        "date_206": "Closed",
        "date_207": "Closed",
        "date_208": "Closed",
        "date_209": "Closed",
        "date_210": "Closed",
        "date_211": "Closed",
        "date_212": "Closed",
        "date_213": "Closed",
        "date_214": "Closed",
        "date_215": "Closed",
        "date_216": "Closed",
        "date_217": "Closed",
        "date_218": "Closed",
        "date_219": "Closed",
        "date_220": "Closed",
        "date_221": "Closed",
        "date_222": "Closed",
        "date_223": "Closed",
        "date_224": "Closed",
        "date_225": "Closed",
        "date_226": "Closed",
        "date_227": "Closed",
        "date_228": 1,
        "date_229": 1,
        "count_60": 1,
        "date_230": 1,
        "date_231": 1,
        "count_61": 1,
        "date_232": 1,
        "date_233": 1,
        "date_234": 1,
        "date_235": 1,
        "date_236": 1,
        "date_237": 1,
        "date_238": 1,
        "date_239": 1,
        "date_240": 1,
        "date_241": 1,
        "date_242": 1,
        "date_243": 1,
        "date_244": 1,
        "date_245": 1,
        "date_246": 1,
        "date_247": 1,
        "date_248": 1,
        "date_249": 1,
        "date_250": 1,
        "date_251": 1,
        "date_252": 1,
        "date_253": 1,
        "date_254": 1,
        "date_255": 1,
        "campsites_32091_campsite_type": "STANDARD ELECTRIC",
        "campsites_32091_type_of_use": "Overnight",
        "campsites_32091_min_num_people": 1,
        "campsites_32091_max_num_people": 8,
        "rating_6": "Single",
        "campsites_32091_hide_external": false,
        "campsites_32091_campsite_rules": null,
        "campsites_32091_supplemental_camping": null,
        "id_11": "32093",
        "campsites_32093_site": "49",
        "campsites_32093_loop": "ALPINE RIDGE ",
        "id_12": "Site-Specific",
        "date_256": "Not Reservable",
        "date_257": "Not Reservable",
        "date_258": "Available",
        "date_259": "Available",
        "date_260": "Available",
        "date_261": "Available",
        "date_262": "Available",
        "date_263": "Available",
        "date_264": "Available",
        "date_265": "Available",
        "date_266": "Available",
        "date_267": "Available",
        "date_268": "Available",
        "date_269": "Available",
        "date_270": "Available",
        "date_271": "Available",
        "date_272": "Available",
        "date_273": "Available",
        "date_274": "Available",
        "date_275": "Available",
        "date_276": "Available",
        "date_277": "Available",
        "date_278": "Available",
        "date_279": "Available",
        "date_280": "Available",
        "date_281": "Available",
        "date_282": "Available",
        "date_283": "Available",
        "date_284": "Available",
        "date_285": "Available",
        "date_286": 1,
        "date_287": 1,
        "campsites_32093_quantities_2026_11_03T00_00_00Z": 1,
        "price_24": 1,
        "date_288": 1,
        "price_25": 1,
        "date_289": 1,
        "price_26": 1,
        "campsites_32093_quantities_2026_11_09T00_00_00Z": 1,
        "date_290": 1,
        "count_62": 1,
        "date_291": 1,
        "campsites_32093_quantities_2026_11_13T00_00_00Z": 1,
        "date_292": 1,
        "price_27": 1,
        "date_293": 1,
        "campsites_32093_quantities_2026_11_17T00_00_00Z": 1,
        "price_28": 1,
        "campsites_32093_quantities_2026_11_19T00_00_00Z": 1,
        "date_294": 1,
        "date_295": 1,
        "date_296": 1,
        "date_297": 1,
        "date_298": 1,
        "date_299": 1,
        "date_300": 1,
        "date_301": 1,
        "date_302": 1,
        "date_303": 1,
        "date_304": 1,
        "campsites_32093_campsite_type": "STANDARD ELECTRIC",
        "campsites_32093_type_of_use": "Overnight",
        "campsites_32093_min_num_people": 1,
        "campsites_32093_max_num_people": 8,
        "rating_7": "Single",
        "campsites_32093_hide_external": false,
        "campsites_32093_campsite_rules": null,
        "campsites_32093_supplemental_camping": null,
        "id_13": "32109",
        "id_14": "08",
        "campsites_32109_loop": "ALPINE RIDGE ",
        "campsites_32109_campsite_reserve_type": "Site-Specific",
        "date_305": "Closed",
        "date_306": "Closed",
        "date_307": "Closed",
        "date_308": "Closed",
        "date_309": "Closed",
        "date_310": "Closed",
        "date_311": "Closed",
        "date_312": "Closed",
        "date_313": "Closed",
        "date_314": "Closed",
        "date_315": "Closed",
        "date_316": "Closed",
        "date_317": "Closed",
        "date_318": "Closed",
        "date_319": "Closed",
        "date_320": "Closed",
        "date_321": "Closed",
        "date_322": "Closed",
        "date_323": "Closed",
        "date_324": "Closed",
        "date_325": "Closed",
        "date_326": "Closed",
        "date_327": "Closed",
        "date_328": "Closed",
        "date_329": "Closed",
        "date_330": "Closed",
        "date_331": "Closed",
        "date_332": "Closed",
        "date_333": "Closed",
        "date_334": "Closed",
        "date_335": 1,
        "price_29": 1,
        "price_30": 1,
        "date_336": 1,
        "date_337": 1,
        "date_338": 1,
        "price_31": 1,
        "date_339": 1,
        "date_340": 1,
        "date_341": 1,
        "price_32": 1,
        "date_342": 1,
        "date_343": 1,
        "date_344": 1,
        "price_33": 1,
        "date_345": 1,
        "price_34": 1,
        "date_346": 1,
        "date_347": 1,
        "price_35": 1,
        "price_36": 1,
        "date_348": 1,
        "price_37": 1,
        "date_349": 1,
        "price_38": 1,
        "price_39": 1,
        "price_40": 1,
        "price_41": 1,
        "date_350": 1,
        "date_351": 1,
        "campsites_32109_campsite_type": "STANDARD ELECTRIC",
        "campsites_32109_type_of_use": "Overnight",
        "campsites_32109_min_num_people": 1,
        "campsites_32109_max_num_people": 8,
        "rating_8": "Single",
        "campsites_32109_hide_external": false,
        "campsites_32109_campsite_rules": null,
        "campsites_32109_supplemental_camping": null,
        "id_15": "32110",
        "campsites_32110_site": "26",
        "campsites_32110_loop": "ALPINE RIDGE ",
        "id_16": "Site-Specific",
        "date_352": "Not Reservable",
        "date_353": "Not Reservable",
        "date_354": "Available",
        "date_355": "Available",
        "date_356": "Available",
        "date_357": "Available",
        "date_358": "Available",
        "date_359": "Available",
        "date_360": "Available",
        "date_361": "Available",
        "date_362": "Available",
        "date_363": "Available",
        "date_364": "Available",
        "date_365": "Available",
        "date_366": "Available",
        "date_367": "Available",
        "date_368": "Available",
        "date_369": "Available",
        "date_370": "Available",
        "date_371": "Available",
        "date_372": "Available",
        "date_373": "Available",
        "date_374": "Available",
        "date_375": "Available",
        "date_376": "Available",
        "date_377": "Available",
        "date_378": "Available",
        "date_379": "Available",
        "date_380": "Available",
        "date_381": "Available",
        "price_42": 1,
        "date_382": 1,
        "price_43": 1,
        "date_383": 1,
        "price_44": 1,
        "price_45": 1,
        "date_384": 1,
        "price_46": 1,
        "date_385": 1,
        "date_386": 1,
        "date_387": 1,
        "price_47": 1,
        "price_48": 1,
        "date_388": 1,
        "date_389": 1,
        "date_390": 1,
        "date_391": 1,
        "price_49": 1,
        "price_50": 1,
        "price_51": 1,
        "date_392": 1,
        "date_393": 1,
        "price_52": 1,
        "date_394": 1,
        "date_395": 1,
        "date_396": 1,
        "price_53": 1,
        "price_54": 1,
        "price_55": 1,
        "price_56": 1,
        "campsites_32110_campsite_type": "STANDARD ELECTRIC",
        "campsites_32110_type_of_use": "Overnight",
        "campsites_32110_min_num_people": 1,
        "campsites_32110_max_num_people": 8,
        "rating_9": "Single",
        "campsites_32110_hide_external": false,
        "description": null,
        "campsites_32110_supplemental_camping": null,
        "id_17": "32133",
        "id_18": "02",
        "campsites_32133_loop": "ALPINE RIDGE ",
        "campsites_32133_campsite_reserve_type": "Site-Specific",
        "date_397": "Closed",
        "date_398": "Closed",
        "date_399": "Closed",
        "date_400": "Closed",
        "date_401": "Closed",
        "date_402": "Closed",
        "date_403": "Closed",
        "date_404": "Closed",
        "date_405": "Closed",
        "date_406": "Closed",
        "date_407": "Closed",
        "date_408": "Closed",
        "date_409": "Closed",
        "date_410": "Closed",
        "date_411": "Closed",
        "date_412": "Closed",
        "date_413": "Closed",
        "date_414": "Closed",
        "date_415": "Closed",
        "date_416": "Closed",
        "date_417": "Closed",
        "date_418": "Closed",
        "date_419": "Closed",
        "date_420": "Closed",
        "date_421": "Closed",
        "date_422": "Closed",
        "date_423": "Closed",
        "date_424": "Closed",
        "date_425": "Closed",
        "date_426": "Closed",
        "price_57": 1,
        "date_427": 1,
        "price_58": 1,
        "price_59": 1,
        "date_428": 1,
        "price_60": 1,
        "date_429": 1,
        "date_430": 1,
        "date_431": 1,
        "campsites_32133_quantities_2026_11_10T00_00_00Z": 1,
        "price_61": 1,
        "price_62": 1,
        "price_63": 1,
        "date_432": 1,
        "price_64": 1,
        "date_433": 1,
        "price_65": 1,
        "price_66": 1,
        "price_67": 1,
        "price_68": 1,
        "date_434": 1,
        "price_69": 1,
        "price_70": 1,
        "price_71": 1,
        "price_72": 1,
        "price_73": 1,
        "date_435": 1,
        "price_74": 1,
        "price_75": 1,
        "price_76": 1,
        "campsites_32133_campsite_type": "STANDARD ELECTRIC",
        "campsites_32133_type_of_use": "Overnight",
        "campsites_32133_min_num_people": 1,
        "campsites_32133_max_num_people": 8,
        "rating_10": "Single",
        "campsites_32133_hide_external": false,
        "campsites_32133_campsite_rules": null,
        "campsites_32133_supplemental_camping": null,
        "id_19": "32145",
        "campsites_32145_site": "43",
        "campsites_32145_loop": "ALPINE RIDGE ",
        "campsites_32145_campsite_reserve_type": "Site-Specific",
        "date_436": "Reserved",
        "date_437": "Reserved",
        "date_438": "Reserved",
        "date_439": "Reserved",
        "date_440": "Reserved",
        "date_441": "Reserved",
        "date_442": "Reserved",
        "date_443": "Reserved",
        "date_444": "Reserved",
        "date_445": "Reserved",
        "date_446": "Reserved",
        "date_447": "Reserved",
        "date_448": "Reserved",
        "date_449": "Reserved",
        "date_450": "Reserved",
        "date_451": "Reserved",
        "date_452": "Reserved",
        "date_453": "Available",
        "date_454": "Available",
        "date_455": "Available",
        "date_456": "Available",
        "date_457": "Available",
        "date_458": "Reserved",
        "date_459": "Reserved",
        "date_460": "Reserved",
        "date_461": "Reserved",
        "date_462": "Available",
        "date_463": "Available",
        "date_464": "Available",
        "date_465": "Available",
        "date_466": 0,
        "date_467": 0,
        "date_468": 0,
        "date_469": 0,
        "price_77": 0,
        "date_470": 0,
        "price_78": 0,
        "date_471": 0,
        "price_79": 0,
        "price_80": 0,
        "date_472": 0,
        "price_81": 0,
        "date_473": 0,
        "date_474": 0,
        "price_82": 0,
        "date_475": 0,
        "date_476": 0,
        "price_83": 1,
        "count_63": 1,
        "date_477": 1,
        "price_84": 1,
        "price_85": 1,
        "date_478": 0,
        "price_86": 0,
        "price_87": 0,
        "date_479": 0,
        "date_480": 1,
        "date_481": 1,
        "price_88": 1,
        "price_89": 1,
        "campsites_32145_campsite_type": "STANDARD ELECTRIC",
        "campsites_32145_type_of_use": "Overnight",
        "campsites_32145_min_num_people": 1,
        "campsites_32145_max_num_people": 8,
        "rating_11": "Single",
        "campsites_32145_hide_external": false,
        "description_2": null,
        "campsites_32145_supplemental_camping": null,
        "id_20": "32155",
        "campsites_32155_site": "19",
        "campsites_32155_loop": "ALPINE RIDGE ",
        "campsites_32155_campsite_reserve_type": "Site-Specific",
        "date_482": "Closed",
        "date_483": "Closed",
        "date_484": "Closed",
        "date_485": "Closed",
        "date_486": "Closed",
        "date_487": "Closed",
        "date_488": "Closed",
        "date_489": "Closed",
        "date_490": "Closed",
        "date_491": "Closed",
        "date_492": "Closed",
        "date_493": "Closed",
        "date_494": "Closed",
        "date_495": "Closed",
        "date_496": "Closed",
        "date_497": "Closed",
        "date_498": "Closed",
        "date_499": "Closed",
        "date_500": "Closed",
        "date_501": "Closed",
        "date_502": "Closed",
        "date_503": "Closed",
        "date_504": "Closed",
        "date_505": "Closed",
        "date_506": "Closed",
        "date_507": "Closed",
        "date_508": "Closed",
        "date_509": "Closed",
        "date_510": "Closed",
        "date_511": "Closed",
        "date_512": 1,
        "date_513": 1,
        "campsites_32155_quantities_2026_11_03T00_00_00Z": 1,
        "date_514": 1,
        "date_515": 1,
        "date_516": 1,
        "price_90": 1,
        "price_91": 1,
        "price_92": 1,
        "price_93": 1,
        "date_517": 1,
        "count_64": 1,
        "date_518": 1,
        "date_519": 1,
        "date_520": 1,
        "date_521": 1,
        "date_522": 1,
        "date_523": 1,
        "price_94": 1,
        "count_65": 1,
        "date_524": 1,
        "date_525": 1,
        "date_526": 1,
        "price_95": 1,
        "price_96": 1,
        "price_97": 1,
        "date_527": 1,
        "date_528": 1,
        "price_98": 1,
        "price_99": 1,
        "campsites_32155_campsite_type": "STANDARD ELECTRIC",
        "campsites_32155_type_of_use": "Overnight",
        "campsites_32155_min_num_people": 1,
        "campsites_32155_max_num_people": 8,
        "rating_12": "Single",
        "campsites_32155_hide_external": false,
        "description_3": null,
        "campsites_32155_supplemental_camping": null,
        "id_21": "32174",
        "campsites_32174_site": "24",
        "campsites_32174_loop": "ALPINE RIDGE ",
        "id_22": "Site-Specific",
        "date_529": "Not Reservable",
        "date_530": "Not Reservable",
        "date_531": "Available",
        "date_532": "Available",
        "date_533": "Available",
        "date_534": "Available",
        "date_535": "Available",
        "date_536": "Available",
        "date_537": "Available",
        "date_538": "Available",
        "date_539": "Available",
        "date_540": "Available",
        "date_541": "Available",
        "date_542": "Available",
        "date_543": "Available",
        "date_544": "Available",
        "date_545": "Available",
        "date_546": "Available",
        "date_547": "Available",
        "date_548": "Available",
        "date_549": "Available",
        "date_550": "Available",
        "date_551": "Available",
        "date_552": "Available",
        "date_553": "Available",
        "date_554": "Available",
        "date_555": "Available",
        "date_556": "Available",
        "date_557": "Available",
        "date_558": "Available",
        "date_559": 1,
        "date_560": 1,
        "price_100": 1,
        "date_561": 1,
        "price_101": 1,
        "date_562": 1,
        "date_563": 1,
        "date_564": 1,
        "campsites_32174_quantities_2026_11_09T00_00_00Z": 1,
        "date_565": 1,
        "date_566": 1,
        "date_567": 1,
        "date_568": 1,
        "date_569": 1,
        "price_102": 1,
        "date_570": 1,
        "date_571": 1,
        "date_572": 1,
        "date_573": 1,
        "date_574": 1,
        "date_575": 1,
        "date_576": 1,
        "date_577": 1,
        "date_578": 1,
        "price_103": 1,
        "date_579": 1,
        "date_580": 1,
        "price_104": 1,
        "price_105": 1,
        "price_106": 1,
        "campsites_32174_campsite_type": "STANDARD ELECTRIC",
        "campsites_32174_type_of_use": "Overnight",
        "campsites_32174_min_num_people": 1,
        "campsites_32174_max_num_people": 8,
        "rating_13": "Single",
        "campsites_32174_hide_external": false,
        "campsites_32174_campsite_rules": null,
        "campsites_32174_supplemental_camping": null,
        "id_23": "32179",
        "campsites_32179_site": "39",
        "campsites_32179_loop": "ALPINE RIDGE ",
        "id_24": "Site-Specific",
        "date_581": "Not Reservable",
        "date_582": "Not Reservable",
        "date_583": "Available",
        "date_584": "Available",
        "date_585": "Available",
        "date_586": "Available",
        "date_587": "Available",
        "date_588": "Available",
        "date_589": "Available",
        "date_590": "Available",
        "date_591": "Available",
        "date_592": "Available",
        "date_593": "Available",
        "date_594": "Available",
        "date_595": "Available",
        "date_596": "Available",
        "date_597": "Available",
        "date_598": "Available",
        "date_599": "Available",
        "date_600": "Available",
        "date_601": "Available",
        "date_602": "Available",
        "date_603": "Available",
        "date_604": "Available",
        "date_605": "Available",
        "date_606": "Available",
        "date_607": "Available",
        "date_608": "Available",
        "date_609": "Available",
        "date_610": "Available",
        "price_107": 1,
        "date_611": 1,
        "price_108": 1,
        "date_612": 1,
        "price_109": 1,
        "date_613": 1,
        "price_110": 1,
        "date_614": 1,
        "date_615": 1,
        "date_616": 1,
        "price_111": 1,
        "date_617": 1,
        "price_112": 1,
        "date_618": 1,
        "price_113": 1,
        "price_114": 1,
        "date_619": 1,
        "date_620": 1,
        "date_621": 1,
        "price_115": 1,
        "price_116": 1,
        "date_622": 1,
        "date_623": 1,
        "price_117": 1,
        "price_118": 1,
        "date_624": 1,
        "date_625": 1,
        "price_119": 1,
        "price_120": 1,
        "date_626": 1,
        "campsites_32179_campsite_type": "STANDARD ELECTRIC",
        "campsites_32179_type_of_use": "Overnight",
        "campsites_32179_min_num_people": 1,
        "campsites_32179_max_num_people": 8,
        "rating_14": "Single",
        "campsites_32179_hide_external": false,
        "campsites_32179_campsite_rules": null,
        "campsites_32179_supplemental_camping": null,
        "id_25": "32189",
        "id_26": "28",
        "campsites_32189_loop": "ALPINE RIDGE ",
        "campsites_32189_campsite_reserve_type": "Site-Specific",
        "date_627": "Not Reservable",
        "date_628": "Not Reservable",
        "date_629": "Available",
        "date_630": "Available",
        "date_631": "Available",
        "date_632": "Available",
        "date_633": "Available",
        "date_634": "Available",
        "date_635": "Available",
        "date_636": "Reserved",
        "date_637": "Available",
        "date_638": "Available",
        "date_639": "Available",
        "date_640": "Available",
        "date_641": "Available",
        "date_642": "Available",
        "date_643": "Available",
        "date_644": "Available",
        "date_645": "Available",
        "date_646": "Available",
        "date_647": "Available",
        "date_648": "Available",
        "date_649": "Available",
        "date_650": "Available",
        "date_651": "Available",
        "date_652": "Available",
        "date_653": "Available",
        "date_654": "Available",
        "date_655": "Available",
        "date_656": "Available",
        "price_121": 1,
        "date_657": 1,
        "campsites_32189_quantities_2026_11_03T00_00_00Z": 1,
        "price_122": 1,
        "price_123": 1,
        "count_66": 1,
        "price_124": 1,
        "date_658": 1,
        "date_659": 1,
        "date_660": 0,
        "price_125": 1,
        "price_126": 1,
        "date_661": 1,
        "price_127": 1,
        "date_662": 1,
        "price_128": 1,
        "date_663": 1,
        "date_664": 1,
        "date_665": 1,
        "price_129": 1,
        "price_130": 1,
        "date_666": 1,
        "date_667": 1,
        "price_131": 1,
        "price_132": 1,
        "date_668": 1,
        "price_133": 1,
        "price_134": 1,
        "date_669": 1,
        "price_135": 1,
        "campsites_32189_campsite_type": "STANDARD ELECTRIC",
        "campsites_32189_type_of_use": "Overnight",
        "campsites_32189_min_num_people": 1,
        "campsites_32189_max_num_people": 8,
        "rating_15": "Single",
        "campsites_32189_hide_external": false,
        "campsites_32189_campsite_rules": null,
        "campsites_32189_supplemental_camping": null,
        "id_27": "32210",
        "campsites_32210_site": "33",
        "campsites_32210_loop": "ALPINE RIDGE ",
        "campsites_32210_campsite_reserve_type": "Site-Specific",
        "date_670": "Reserved",
        "date_671": "Reserved",
        "date_672": "Reserved",
        "date_673": "Reserved",
        "date_674": "Reserved",
        "date_675": "Reserved",
        "date_676": "Reserved",
        "date_677": "Reserved",
        "date_678": "Available",
        "date_679": "Available",
        "date_680": "Available",
        "date_681": "Available",
        "date_682": "Available",
        "date_683": "Available",
        "date_684": "Reserved",
        "date_685": "Reserved",
        "date_686": "Reserved",
        "date_687": "Reserved",
        "date_688": "Reserved",
        "date_689": "Reserved",
        "date_690": "Reserved",
        "date_691": "Available",
        "date_692": "Reserved",
        "date_693": "Reserved",
        "date_694": "Reserved",
        "date_695": "Reserved",
        "date_696": "Reserved",
        "date_697": "Reserved",
        "date_698": "Reserved",
        "date_699": "Available",
        "date_700": 0,
        "date_701": 0,
        "date_702": 0,
        "date_703": 0,
        "date_704": 0,
        "date_705": 0,
        "date_706": 0,
        "date_707": 0,
        "price_136": 1,
        "date_708": 1,
        "date_709": 1,
        "date_710": 1,
        "date_711": 1,
        "price_137": 1,
        "price_138": 0,
        "date_712": 0,
        "date_713": 0,
        "date_714": 0,
        "date_715": 0,
        "date_716": 0,
        "date_717": 0,
        "price_139": 1,
        "date_718": 0,
        "date_719": 0,
        "date_720": 0,
        "date_721": 0,
        "price_140": 0,
        "date_722": 0,
        "date_723": 0,
        "date_724": 1,
        "campsites_32210_campsite_type": "STANDARD ELECTRIC",
        "campsites_32210_type_of_use": "Overnight",
        "campsites_32210_min_num_people": 1,
        "campsites_32210_max_num_people": 8,
        "rating_16": "Single",
        "campsites_32210_hide_external": false,
        "campsites_32210_campsite_rules": null,
        "campsites_32210_supplemental_camping": null,
        "id_28": "32211",
        "id_29": "25",
        "campsites_32211_loop": "ALPINE RIDGE ",
        "campsites_32211_campsite_reserve_type": "Site-Specific",
        "date_725": "Not Reservable",
        "date_726": "Not Reservable",
        "date_727": "Available",
        "date_728": "Available",
        "date_729": "Available",
        "date_730": "Available",
        "date_731": "Available",
        "date_732": "Available",
        "date_733": "Available",
        "date_734": "Available",
        "date_735": "Available",
        "date_736": "Available",
        "date_737": "Available",
        "date_738": "Available",
        "date_739": "Available",
        "date_740": "Available",
        "date_741": "Available",
        "date_742": "Available",
        "date_743": "Available",
        "date_744": "Reserved",
        "date_745": "Reserved",
        "date_746": "Reserved",
        "date_747": "Reserved",
        "date_748": "Reserved",
        "date_749": "Reserved",
        "date_750": "Reserved",
        "date_751": "Available",
        "date_752": "Available",
        "date_753": "Available",
        "date_754": "Available",
        "date_755": 1,
        "date_756": 1,
        "date_757": 1,
        "price_141": 1,
        "price_142": 1,
        "price_143": 1,
        "date_758": 1,
        "price_144": 1,
        "date_759": 1,
        "date_760": 1,
        "price_145": 1,
        "date_761": 1,
        "date_762": 1,
        "date_763": 1,
        "price_146": 1,
        "date_764": 1,
        "date_765": 1,
        "date_766": 1,
        "date_767": 1,
        "date_768": 0,
        "price_147": 0,
        "date_769": 0,
        "date_770": 0,
        "date_771": 0,
        "date_772": 0,
        "date_773": 0,
        "price_148": 1,
        "price_149": 1,
        "date_774": 1,
        "price_150": 1,
        "campsites_32211_campsite_type": "STANDARD ELECTRIC",
        "campsites_32211_type_of_use": "Overnight",
        "campsites_32211_min_num_people": 1,
        "campsites_32211_max_num_people": 8,
        "rating_17": "Single",
        "campsites_32211_hide_external": false,
        "campsites_32211_campsite_rules": null,
        "campsites_32211_supplemental_camping": null,
        "id_30": "32258",
        "id_31": "32",
        "campsites_32258_loop": "ALPINE RIDGE ",
        "campsites_32258_campsite_reserve_type": "Site-Specific",
        "date_775": "Not Reservable",
        "date_776": "Not Reservable",
        "date_777": "Available",
        "date_778": "Available",
        "date_779": "Available",
        "date_780": "Available",
        "date_781": "Available",
        "date_782": "Available",
        "date_783": "Available",
        "date_784": "Available",
        "date_785": "Available",
        "date_786": "Available",
        "date_787": "Available",
        "date_788": "Available",
        "date_789": "Available",
        "date_790": "Available",
        "date_791": "Available",
        "date_792": "Available",
        "date_793": "Available",
        "date_794": "Available",
        "date_795": "Available",
        "date_796": "Available",
        "date_797": "Available",
        "date_798": "Available",
        "date_799": "Available",
        "date_800": "Available",
        "date_801": "Available",
        "date_802": "Available",
        "date_803": "Available",
        "date_804": "Available",
        "date_805": 1,
        "date_806": 1,
        "date_807": 1,
        "date_808": 1,
        "date_809": 1,
        "price_151": 1,
        "price_152": 1,
        "date_810": 1,
        "price_153": 1,
        "date_811": 1,
        "date_812": 1,
        "date_813": 1,
        "date_814": 1,
        "date_815": 1,
        "price_154": 1,
        "date_816": 1,
        "price_155": 1,
        "date_817": 1,
        "date_818": 1,
        "date_819": 1,
        "price_156": 1,
        "date_820": 1,
        "date_821": 1,
        "price_157": 1,
        "date_822": 1,
        "date_823": 1,
        "price_158": 1,
        "date_824": 1,
        "date_825": 1,
        "price_159": 1,
        "campsites_32258_campsite_type": "STANDARD ELECTRIC",
        "campsites_32258_type_of_use": "Overnight",
        "campsites_32258_min_num_people": 1,
        "campsites_32258_max_num_people": 8,
        "rating_18": "Single",
        "campsites_32258_hide_external": false,
        "campsites_32258_campsite_rules": null,
        "campsites_32258_supplemental_camping": null,
        "id_32": "32307",
        "campsites_32307_site": "14",
        "campsites_32307_loop": "ALPINE RIDGE ",
        "campsites_32307_campsite_reserve_type": "Site-Specific",
        "date_826": "Closed",
        "date_827": "Closed",
        "date_828": "Closed",
        "date_829": "Closed",
        "date_830": "Closed",
        "date_831": "Closed",
        "date_832": "Closed",
        "date_833": "Closed",
        "date_834": "Closed",
        "date_835": "Closed",
        "date_836": "Closed",
        "date_837": "Closed",
        "date_838": "Closed",
        "date_839": "Closed",
        "date_840": "Closed",
        "date_841": "Closed",
        "date_842": "Closed",
        "date_843": "Closed",
        "date_844": "Closed",
        "date_845": "Closed",
        "date_846": "Closed",
        "date_847": "Closed",
        "date_848": "Closed",
        "date_849": "Closed",
        "date_850": "Closed",
        "date_851": "Closed",
        "date_852": "Closed",
        "date_853": "Closed",
        "date_854": "Closed",
        "date_855": "Closed",
        "date_856": 1,
        "price_160": 1,
        "price_161": 1,
        "price_162": 1,
        "price_163": 1,
        "date_857": 1,
        "date_858": 1,
        "date_859": 1,
        "date_860": 1,
        "price_164": 1,
        "date_861": 1,
        "price_165": 1,
        "date_862": 1,
        "date_863": 1,
        "date_864": 1,
        "date_865": 1,
        "price_166": 1,
        "price_167": 1,
        "date_866": 1,
        "price_168": 1,
        "price_169": 1,
        "price_170": 1,
        "date_867": 1,
        "price_171": 1,
        "date_868": 1,
        "date_869": 1,
        "price_172": 1,
        "date_870": 1,
        "price_173": 1,
        "date_871": 1,
        "campsites_32307_campsite_type": "STANDARD ELECTRIC",
        "campsites_32307_type_of_use": "Overnight",
        "campsites_32307_min_num_people": 1,
        "campsites_32307_max_num_people": 8,
        "rating_19": "Single",
        "campsites_32307_hide_external": false,
        "description_4": null,
        "campsites_32307_supplemental_camping": null,
        "id_33": "32345",
        "campsites_32345_site": "47",
        "campsites_32345_loop": "ALPINE RIDGE ",
        "campsites_32345_campsite_reserve_type": "Site-Specific",
        "date_872": "Not Reservable",
        "date_873": "Not Reservable",
        "date_874": "Available",
        "date_875": "Available",
        "date_876": "Available",
        "date_877": "Available",
        "date_878": "Available",
        "date_879": "Available",
        "date_880": "Available",
        "date_881": "Available",
        "date_882": "Available",
        "date_883": "Available",
        "date_884": "Available",
        "date_885": "Available",
        "date_886": "Available",
        "date_887": "Available",
        "date_888": "Available",
        "date_889": "Available",
        "date_890": "Available",
        "date_891": "Available",
        "date_892": "Available",
        "date_893": "Available",
        "date_894": "Available",
        "date_895": "Available",
        "date_896": "Available",
        "date_897": "Available",
        "date_898": "Available",
        "date_899": "Available",
        "date_900": "Available",
        "date_901": "Available",
        "date_902": 1,
        "count_67": 1,
        "price_174": 1,
        "price_175": 1,
        "price_176": 1,
        "price_177": 1,
        "date_903": 1,
        "count_68": 1,
        "price_178": 1,
        "date_904": 1,
        "price_179": 1,
        "price_180": 1,
        "price_181": 1,
        "price_182": 1,
        "price_183": 1,
        "price_184": 1,
        "date_905": 1,
        "date_906": 1,
        "price_185": 1,
        "date_907": 1,
        "date_908": 1,
        "date_909": 1,
        "price_186": 1,
        "price_187": 1,
        "price_188": 1,
        "date_910": 1,
        "date_911": 1,
        "price_189": 1,
        "date_912": 1,
        "date_913": 1,
        "campsites_32345_campsite_type": "STANDARD ELECTRIC",
        "campsites_32345_type_of_use": "Overnight",
        "campsites_32345_min_num_people": 1,
        "campsites_32345_max_num_people": 8,
        "rating_20": "Single",
        "campsites_32345_hide_external": false,
        "description_5": null,
        "campsites_32345_supplemental_camping": null,
        "id_34": "32348",
        "campsites_32348_site": "46",
        "campsites_32348_loop": "ALPINE RIDGE ",
        "campsites_32348_campsite_reserve_type": "Site-Specific",
        "date_914": "Reserved",
        "date_915": "Reserved",
        "date_916": "Reserved",
        "date_917": "Reserved",
        "date_918": "Reserved",
        "date_919": "Reserved",
        "date_920": "Reserved",
        "date_921": "Reserved",
        "date_922": "Reserved",
        "date_923": "Reserved",
        "date_924": "Reserved",
        "date_925": "Reserved",
        "date_926": "Reserved",
        "date_927": "Reserved",
        "date_928": "Reserved",
        "date_929": "Reserved",
        "date_930": "Reserved",
        "date_931": "Reserved",
        "date_932": "Reserved",
        "date_933": "Reserved",
        "date_934": "Reserved",
        "date_935": "Reserved",
        "date_936": "Available",
        "date_937": "Available",
        "date_938": "Available",
        "date_939": "Available",
        "date_940": "Available",
        "date_941": "Available",
        "date_942": "Available",
        "date_943": "Available",
        "price_190": 0,
        "date_944": 0,
        "campsites_32348_quantities_2026_11_03T00_00_00Z": 0,
        "price_191": 0,
        "campsites_32348_quantities_2026_11_05T00_00_00Z": 0,
        "price_192": 0,
        "price_193": 0,
        "date_945": 0,
        "price_194": 0,
        "price_195": 0,
        "price_196": 0,
        "price_197": 0,
        "date_946": 0,
        "price_198": 0,
        "price_199": 0,
        "price_200": 0,
        "price_201": 0,
        "price_202": 0,
        "campsites_32348_quantities_2026_11_19T00_00_00Z": 0,
        "price_203": 0,
        "price_204": 0,
        "price_205": 0,
        "price_206": 1,
        "price_207": 1,
        "price_208": 1,
        "price_209": 1,
        "price_210": 1,
        "campsites_32348_quantities_2026_11_28T00_00_00Z": 1,
        "price_211": 1,
        "price_212": 1,
        "campsites_32348_campsite_type": "STANDARD ELECTRIC",
        "campsites_32348_type_of_use": "Overnight",
        "campsites_32348_min_num_people": 1,
        "campsites_32348_max_num_people": 8,
        "rating_21": "Single",
        "campsites_32348_hide_external": false,
        "campsites_32348_campsite_rules": null,
        "campsites_32348_supplemental_camping": null,
        "id_35": "32362",
        "campsites_32362_site": "17",
        "campsites_32362_loop": "ALPINE RIDGE ",
        "campsites_32362_campsite_reserve_type": "Site-Specific",
        "date_947": "Closed",
        "date_948": "Closed",
        "date_949": "Closed",
        "date_950": "Closed",
        "date_951": "Closed",
        "date_952": "Closed",
        "date_953": "Closed",
        "date_954": "Closed",
        "date_955": "Closed",
        "date_956": "Closed",
        "date_957": "Closed",
        "date_958": "Closed",
        "date_959": "Closed",
        "date_960": "Closed",
        "date_961": "Closed",
        "date_962": "Closed",
        "date_963": "Closed",
        "date_964": "Closed",
        "date_965": "Closed",
        "date_966": "Closed",
        "date_967": "Closed",
        "date_968": "Closed",
        "date_969": "Closed",
        "date_970": "Closed",
        "date_971": "Closed",
        "date_972": "Closed",
        "date_973": "Closed",
        "date_974": "Closed",
        "date_975": "Closed",
        "date_976": "Closed",
        "date_977": 1,
        "date_978": 1,
        "price_213": 1,
        "date_979": 1,
        "price_214": 1,
        "date_980": 1,
        "date_981": 1,
        "date_982": 1,
        "date_983": 1,
        "price_215": 1,
        "price_216": 1,
        "count_69": 1,
        "date_984": 1,
        "price_217": 1,
        "date_985": 1,
        "date_986": 1,
        "count_70": 1,
        "date_987": 1,
        "date_988": 1,
        "date_989": 1,
        "date_990": 1,
        "price_218": 1,
        "date_991": 1,
        "price_219": 1,
        "date_992": 1,
        "date_993": 1,
        "date_994": 1,
        "date_995": 1,
        "date_996": 1,
        "date_997": 1,
        "campsites_32362_campsite_type": "STANDARD ELECTRIC",
        "campsites_32362_type_of_use": "Overnight",
        "campsites_32362_min_num_people": 1,
        "campsites_32362_max_num_people": 8,
        "rating_22": "Single",
        "campsites_32362_hide_external": false,
        "description_6": null,
        "campsites_32362_supplemental_camping": null,
        "id_36": "32385",
        "campsites_32385_site": "29",
        "campsites_32385_loop": "ALPINE RIDGE ",
        "campsites_32385_campsite_reserve_type": "Site-Specific",
        "date_998": "Reserved",
        "date_999": "Reserved",
        "date_1000": "Reserved",
        "date_1001": "Reserved",
        "date_1002": "Available",
        "date_1003": "Available",
        "date_1004": "Available",
        "date_1005": "Available",
        "date_1006": "Available",
        "date_1007": "Available",
        "date_1008": "Available",
        "date_1009": "Available",
        "date_1010": "Available",
        "date_1011": "Available",
        "date_1012": "Available",
        "date_1013": "Available",
        "date_1014": "Available",
        "date_1015": "Available",
        "date_1016": "Available",
        "date_1017": "Reserved",
        "date_1018": "Reserved",
        "date_1019": "Reserved",
        "date_1020": "Reserved",
        "date_1021": "Reserved",
        "date_1022": "Reserved",
        "date_1023": "Reserved",
        "date_1024": "Reserved",
        "date_1025": "Reserved",
        "date_1026": "Available",
        "date_1027": "Available",
        "price_220": 0,
        "date_1028": 0,
        "price_221": 0,
        "price_222": 0,
        "price_223": 1,
        "price_224": 1,
        "date_1029": 1,
        "date_1030": 1,
        "price_225": 1,
        "date_1031": 1,
        "price_226": 1,
        "date_1032": 1,
        "price_227": 1,
        "price_228": 1,
        "price_229": 1,
        "date_1033": 1,
        "date_1034": 1,
        "price_230": 1,
        "date_1035": 1,
        "price_231": 0,
        "date_1036": 0,
        "price_232": 0,
        "price_233": 0,
        "date_1037": 0,
        "date_1038": 0,
        "price_234": 0,
        "price_235": 0,
        "date_1039": 0,
        "campsites_32385_quantities_2026_11_29T00_00_00Z": 1,
        "price_236": 1,
        "campsites_32385_campsite_type": "STANDARD ELECTRIC",
        "campsites_32385_type_of_use": "Overnight",
        "campsites_32385_min_num_people": 1,
        "campsites_32385_max_num_people": 8,
        "rating_23": "Single",
        "campsites_32385_hide_external": false,
        "campsites_32385_campsite_rules": null,
        "campsites_32385_supplemental_camping": null,
        "id_37": "32453",
        "campsites_32453_site": "16",
        "campsites_32453_loop": "ALPINE RIDGE ",
        "id_38": "Site-Specific",
        "date_1040": "Closed",
        "date_1041": "Closed",
        "date_1042": "Closed",
        "date_1043": "Closed",
        "date_1044": "Closed",
        "date_1045": "Closed",
        "date_1046": "Closed",
        "date_1047": "Closed",
        "date_1048": "Closed",
        "date_1049": "Closed",
        "date_1050": "Closed",
        "date_1051": "Closed",
        "date_1052": "Closed",
        "date_1053": "Closed",
        "date_1054": "Closed",
        "date_1055": "Closed",
        "date_1056": "Closed",
        "date_1057": "Closed",
        "date_1058": "Closed",
        "date_1059": "Closed",
        "date_1060": "Closed",
        "date_1061": "Closed",
        "date_1062": "Closed",
        "date_1063": "Closed",
        "date_1064": "Closed",
        "date_1065": "Closed",
        "date_1066": "Closed",
        "date_1067": "Closed",
        "date_1068": "Closed",
        "date_1069": "Closed",
        "date_1070": 1,
        "count_71": 1,
        "price_237": 1,
        "date_1071": 1,
        "date_1072": 1,
        "price_238": 1,
        "price_239": 1,
        "price_240": 1,
        "price_241": 1,
        "price_242": 1,
        "date_1073": 1,
        "price_243": 1,
        "price_244": 1,
        "price_245": 1,
        "price_246": 1,
        "price_247": 1,
        "price_248": 1,
        "date_1074": 1,
        "count_72": 1,
        "date_1075": 1,
        "price_249": 1,
        "price_250": 1,
        "price_251": 1,
        "price_252": 1,
        "price_253": 1,
        "date_1076": 1,
        "price_254": 1,
        "price_255": 1,
        "price_256": 1,
        "price_257": 1,
        "campsites_32453_campsite_type": "STANDARD ELECTRIC",
        "campsites_32453_type_of_use": "Overnight",
        "campsites_32453_min_num_people": 1,
        "campsites_32453_max_num_people": 8,
        "rating_24": "Single",
        "campsites_32453_hide_external": false,
        "campsites_32453_campsite_rules": null,
        "campsites_32453_supplemental_camping": null,
        "id_39": "32458",
        "campsites_32458_site": "38",
        "campsites_32458_loop": "ALPINE RIDGE ",
        "campsites_32458_campsite_reserve_type": "Site-Specific",
        "date_1077": "Not Reservable",
        "date_1078": "Not Reservable",
        "date_1079": "Available",
        "date_1080": "Available",
        "date_1081": "Available",
        "date_1082": "Available",
        "date_1083": "Available",
        "date_1084": "Available",
        "date_1085": "Available",
        "date_1086": "Available",
        "date_1087": "Available",
        "date_1088": "Reserved",
        "date_1089": "Reserved",
        "date_1090": "Reserved",
        "date_1091": "Available",
        "date_1092": "Available",
        "date_1093": "Available",
        "date_1094": "Available",
        "date_1095": "Available",
        "date_1096": "Reserved",
        "date_1097": "Reserved",
        "date_1098": "Available",
        "date_1099": "Available",
        "date_1100": "Available",
        "date_1101": "Available",
        "date_1102": "Available",
        "date_1103": "Available",
        "date_1104": "Available",
        "date_1105": "Available",
        "date_1106": "Available",
        "campsites_32458_quantities_2026_11_01T00_00_00Z": 1,
        "price_258": 1,
        "price_259": 1,
        "price_260": 1,
        "count_73": 1,
        "price_261": 1,
        "price_262": 1,
        "campsites_32458_quantities_2026_11_08T00_00_00Z": 1,
        "campsites_32458_quantities_2026_11_09T00_00_00Z": 1,
        "price_263": 1,
        "date_1107": 1,
        "price_264": 0,
        "count_74": 0,
        "count_75": 0,
        "price_265": 1,
        "price_266": 1,
        "date_1108": 1,
        "price_267": 1,
        "price_268": 1,
        "date_1109": 0,
        "price_269": 0,
        "price_270": 1,
        "campsites_32458_quantities_2026_11_23T00_00_00Z": 1,
        "date_1110": 1,
        "price_271": 1,
        "price_272": 1,
        "price_273": 1,
        "date_1111": 1,
        "price_274": 1,
        "price_275": 1,
        "campsites_32458_campsite_type": "STANDARD ELECTRIC",
        "campsites_32458_type_of_use": "Overnight",
        "campsites_32458_min_num_people": 1,
        "campsites_32458_max_num_people": 8,
        "rating_25": "Single",
        "campsites_32458_hide_external": false,
        "description_7": null,
        "campsites_32458_supplemental_camping": null,
        "id_40": "32459",
        "campsites_32459_site": "12",
        "campsites_32459_loop": "ALPINE RIDGE ",
        "id_41": "Site-Specific",
        "date_1112": "Closed",
        "date_1113": "Closed",
        "date_1114": "Closed",
        "date_1115": "Closed",
        "date_1116": "Closed",
        "date_1117": "Closed",
        "date_1118": "Closed",
        "date_1119": "Closed",
        "date_1120": "Closed",
        "date_1121": "Closed",
        "date_1122": "Closed",
        "date_1123": "Closed",
        "date_1124": "Closed",
        "date_1125": "Closed",
        "date_1126": "Closed",
        "date_1127": "Closed",
        "date_1128": "Closed",
        "date_1129": "Closed",
        "date_1130": "Closed",
        "date_1131": "Closed",
        "date_1132": "Closed",
        "date_1133": "Closed",
        "date_1134": "Closed",
        "date_1135": "Closed",
        "date_1136": "Closed",
        "date_1137": "Closed",
        "date_1138": "Closed",
        "date_1139": "Closed",
        "date_1140": "Closed",
        "date_1141": "Closed",
        "date_1142": 1,
        "date_1143": 1,
        "date_1144": 1,
        "price_276": 1,
        "price_277": 1,
        "date_1145": 1,
        "date_1146": 1,
        "price_278": 1,
        "campsites_32459_quantities_2026_11_09T00_00_00Z": 1,
        "date_1147": 1,
        "date_1148": 1,
        "date_1149": 1,
        "date_1150": 1,
        "date_1151": 1,
        "price_279": 1,
        "price_280": 1,
        "date_1152": 1,
        "campsites_32459_quantities_2026_11_18T00_00_00Z": 1,
        "price_281": 1,
        "date_1153": 1,
        "date_1154": 1,
        "date_1155": 1,
        "price_282": 1,
        "date_1156": 1,
        "price_283": 1,
        "price_284": 1,
        "price_285": 1,
        "date_1157": 1,
        "price_286": 1,
        "count_76": 1,
        "campsites_32459_campsite_type": "STANDARD ELECTRIC",
        "campsites_32459_type_of_use": "Overnight",
        "campsites_32459_min_num_people": 1,
        "campsites_32459_max_num_people": 8,
        "rating_26": "Single",
        "campsites_32459_hide_external": false,
        "description_8": null,
        "campsites_32459_supplemental_camping": null,
        "id_42": "32475",
        "campsites_32475_site": "04",
        "campsites_32475_loop": "ALPINE RIDGE ",
        "id_43": "Site-Specific",
        "date_1158": "Closed",
        "date_1159": "Closed",
        "date_1160": "Closed",
        "date_1161": "Closed",
        "date_1162": "Closed",
        "date_1163": "Closed",
        "date_1164": "Closed",
        "date_1165": "Closed",
        "date_1166": "Closed",
        "date_1167": "Closed",
        "date_1168": "Closed",
        "date_1169": "Closed",
        "date_1170": "Closed",
        "date_1171": "Closed",
        "date_1172": "Closed",
        "date_1173": "Closed",
        "date_1174": "Closed",
        "date_1175": "Closed",
        "date_1176": "Closed",
        "date_1177": "Closed",
        "date_1178": "Closed",
        "date_1179": "Closed",
        "date_1180": "Closed",
        "date_1181": "Closed",
        "date_1182": "Closed",
        "date_1183": "Closed",
        "date_1184": "Closed",
        "date_1185": "Closed",
        "date_1186": "Closed",
        "date_1187": "Closed",
        "date_1188": 1,
        "date_1189": 1,
        "campsites_32475_quantities_2026_11_03T00_00_00Z": 1,
        "date_1190": 1,
        "campsites_32475_quantities_2026_11_05T00_00_00Z": 1,
        "price_287": 1,
        "price_288": 1,
        "price_289": 1,
        "date_1191": 1,
        "campsites_32475_quantities_2026_11_10T00_00_00Z": 1,
        "price_290": 1,
        "date_1192": 1,
        "date_1193": 1,
        "price_291": 1,
        "date_1194": 1,
        "price_292": 1,
        "price_293": 1,
        "campsites_32475_quantities_2026_11_18T00_00_00Z": 1,
        "price_294": 1,
        "price_295": 1,
        "price_296": 1,
        "date_1195": 1,
        "date_1196": 1,
        "date_1197": 1,
        "date_1198": 1,
        "date_1199": 1,
        "date_1200": 1,
        "date_1201": 1,
        "date_1202": 1,
        "date_1203": 1,
        "campsites_32475_campsite_type": "STANDARD ELECTRIC",
        "campsites_32475_type_of_use": "Overnight",
        "campsites_32475_min_num_people": 1,
        "campsites_32475_max_num_people": 8,
        "rating_27": "Single",
        "campsites_32475_hide_external": false,
        "campsites_32475_campsite_rules": null,
        "campsites_32475_supplemental_camping": null,
        "id_44": "32476",
        "campsites_32476_site": "37",
        "campsites_32476_loop": "ALPINE RIDGE ",
        "campsites_32476_campsite_reserve_type": "Site-Specific",
        "date_1204": "Not Reservable",
        "date_1205": "Not Reservable",
        "date_1206": "Available",
        "date_1207": "Available",
        "date_1208": "Available",
        "date_1209": "Available",
        "date_1210": "Available",
        "date_1211": "Available",
        "date_1212": "Available",
        "date_1213": "Available",
        "date_1214": "Available",
        "date_1215": "Available",
        "date_1216": "Available",
        "date_1217": "Available",
        "date_1218": "Available",
        "date_1219": "Available",
        "date_1220": "Available",
        "date_1221": "Available",
        "date_1222": "Available",
        "date_1223": "Reserved",
        "date_1224": "Reserved",
        "date_1225": "Reserved",
        "date_1226": "Reserved",
        "date_1227": "Reserved",
        "date_1228": "Reserved",
        "date_1229": "Reserved",
        "date_1230": "Reserved",
        "date_1231": "Reserved",
        "date_1232": "Available",
        "date_1233": "Available",
        "date_1234": 1,
        "date_1235": 1,
        "date_1236": 1,
        "date_1237": 1,
        "date_1238": 1,
        "price_297": 1,
        "date_1239": 1,
        "date_1240": 1,
        "campsites_32476_quantities_2026_11_09T00_00_00Z": 1,
        "price_298": 1,
        "date_1241": 1,
        "date_1242": 1,
        "date_1243": 1,
        "date_1244": 1,
        "date_1245": 1,
        "date_1246": 1,
        "date_1247": 1,
        "date_1248": 1,
        "date_1249": 1,
        "price_299": 0,
        "price_300": 0,
        "date_1250": 0,
        "date_1251": 0,
        "date_1252": 0,
        "date_1253": 0,
        "date_1254": 0,
        "date_1255": 0,
        "date_1256": 0,
        "date_1257": 1,
        "price_301": 1,
        "campsites_32476_campsite_type": "STANDARD ELECTRIC",
        "campsites_32476_type_of_use": "Overnight",
        "campsites_32476_min_num_people": 1,
        "campsites_32476_max_num_people": 8,
        "rating_28": "Single",
        "campsites_32476_hide_external": false,
        "description_9": null,
        "campsites_32476_supplemental_camping": null,
        "id_45": "32503",
        "campsites_32503_site": "18",
        "campsites_32503_loop": "ALPINE RIDGE ",
        "campsites_32503_campsite_reserve_type": "Site-Specific",
        "date_1258": "Closed",
        "date_1259": "Closed",
        "date_1260": "Closed",
        "date_1261": "Closed",
        "date_1262": "Closed",
        "date_1263": "Closed",
        "date_1264": "Closed",
        "date_1265": "Closed",
        "date_1266": "Closed",
        "date_1267": "Closed",
        "date_1268": "Closed",
        "date_1269": "Closed",
        "date_1270": "Closed",
        "date_1271": "Closed",
        "date_1272": "Closed",
        "date_1273": "Closed",
        "date_1274": "Closed",
        "date_1275": "Closed",
        "date_1276": "Closed",
        "date_1277": "Closed",
        "date_1278": "Closed",
        "date_1279": "Closed",
        "date_1280": "Closed",
        "date_1281": "Closed",
        "date_1282": "Closed",
        "date_1283": "Closed",
        "date_1284": "Closed",
        "date_1285": "Closed",
        "date_1286": "Closed",
        "date_1287": "Closed",
        "date_1288": 1,
        "date_1289": 1,
        "date_1290": 1,
        "price_302": 1,
        "date_1291": 1,
        "count_77": 1,
        "campsites_32503_quantities_2026_11_07T00_00_00Z": 1,
        "count_78": 1,
        "date_1292": 1,
        "campsites_32503_quantities_2026_11_10T00_00_00Z": 1,
        "date_1293": 1,
        "date_1294": 1,
        "price_303": 1,
        "date_1295": 1,
        "campsites_32503_quantities_2026_11_15T00_00_00Z": 1,
        "date_1296": 1,
        "date_1297": 1,
        "campsites_32503_quantities_2026_11_18T00_00_00Z": 1,
        "date_1298": 1,
        "date_1299": 1,
        "price_304": 1,
        "date_1300": 1,
        "price_305": 1,
        "price_306": 1,
        "date_1301": 1,
        "date_1302": 1,
        "date_1303": 1,
        "date_1304": 1,
        "price_307": 1,
        "campsites_32503_quantities_2026_11_30T00_00_00Z": 1,
        "campsites_32503_campsite_type": "STANDARD ELECTRIC",
        "campsites_32503_type_of_use": "Overnight",
        "campsites_32503_min_num_people": 1,
        "campsites_32503_max_num_people": 8,
        "rating_29": "Single",
        "campsites_32503_hide_external": false,
        "description_10": null,
        "campsites_32503_supplemental_camping": null,
        "id_46": "32508",
        "campsites_32508_site": "36",
        "campsites_32508_loop": "ALPINE RIDGE ",
        "campsites_32508_campsite_reserve_type": "Site-Specific",
        "date_1305": "Not Reservable",
        "date_1306": "Not Reservable",
        "date_1307": "Available",
        "date_1308": "Available",
        "date_1309": "Available",
        "date_1310": "Available",
        "date_1311": "Available",
        "date_1312": "Available",
        "date_1313": "Available",
        "date_1314": "Available",
        "date_1315": "Available",
        "date_1316": "Available",
        "date_1317": "Available",
        "date_1318": "Available",
        "date_1319": "Available",
        "date_1320": "Reserved",
        "date_1321": "Reserved",
        "date_1322": "Reserved",
        "date_1323": "Reserved",
        "date_1324": "Reserved",
        "date_1325": "Reserved",
        "date_1326": "Reserved",
        "date_1327": "Reserved",
        "date_1328": "Reserved",
        "date_1329": "Reserved",
        "date_1330": "Reserved",
        "date_1331": "Reserved",
        "date_1332": "Reserved",
        "date_1333": "Reserved",
        "date_1334": "Available",
        "date_1335": 1,
        "date_1336": 1,
        "price_308": 1,
        "date_1337": 1,
        "price_309": 1,
        "date_1338": 1,
        "date_1339": 1,
        "price_310": 1,
        "date_1340": 1,
        "date_1341": 1,
        "price_311": 1,
        "date_1342": 1,
        "date_1343": 1,
        "date_1344": 1,
        "price_312": 1,
        "date_1345": 0,
        "date_1346": 0,
        "date_1347": 0,
        "date_1348": 0,
        "date_1349": 0,
        "date_1350": 0,
        "date_1351": 0,
        "price_313": 0,
        "price_314": 0,
        "date_1352": 0,
        "date_1353": 0,
        "date_1354": 0,
        "date_1355": 0,
        "date_1356": 0,
        "date_1357": 1,
        "campsites_32508_campsite_type": "STANDARD ELECTRIC",
        "campsites_32508_type_of_use": "Overnight",
        "campsites_32508_min_num_people": 1,
        "campsites_32508_max_num_people": 8,
        "rating_30": "Single",
        "campsites_32508_hide_external": false,
        "description_11": null,
        "campsites_32508_supplemental_camping": null,
        "id_47": "32515",
        "campsites_32515_site": "01",
        "campsites_32515_loop": "ALPINE RIDGE ",
        "campsites_32515_campsite_reserve_type": "Site-Specific",
        "date_1358": "Closed",
        "date_1359": "Closed",
        "date_1360": "Closed",
        "date_1361": "Closed",
        "date_1362": "Closed",
        "date_1363": "Closed",
        "date_1364": "Closed",
        "date_1365": "Closed",
        "date_1366": "Closed",
        "date_1367": "Closed",
        "date_1368": "Closed",
        "date_1369": "Closed",
        "date_1370": "Closed",
        "date_1371": "Closed",
        "date_1372": "Closed",
        "date_1373": "Closed",
        "date_1374": "Closed",
        "date_1375": "Closed",
        "date_1376": "Closed",
        "date_1377": "Closed",
        "date_1378": "Closed",
        "date_1379": "Closed",
        "date_1380": "Closed",
        "date_1381": "Closed",
        "date_1382": "Closed",
        "date_1383": "Closed",
        "date_1384": "Closed",
        "date_1385": "Closed",
        "date_1386": "Closed",
        "date_1387": "Closed",
        "price_315": 1,
        "campsites_32515_quantities_2026_11_02T00_00_00Z": 1,
        "price_316": 1,
        "count_79": 1,
        "campsites_32515_quantities_2026_11_05T00_00_00Z": 1,
        "date_1388": 1,
        "price_317": 1,
        "campsites_32515_quantities_2026_11_08T00_00_00Z": 1,
        "price_318": 1,
        "price_319": 1,
        "date_1389": 1,
        "campsites_32515_quantities_2026_11_12T00_00_00Z": 1,
        "price_320": 1,
        "date_1390": 1,
        "date_1391": 1,
        "date_1392": 1,
        "campsites_32515_quantities_2026_11_17T00_00_00Z": 1,
        "campsites_32515_quantities_2026_11_18T00_00_00Z": 1,
        "campsites_32515_quantities_2026_11_19T00_00_00Z": 1,
        "date_1393": 1,
        "campsites_32515_quantities_2026_11_21T00_00_00Z": 1,
        "campsites_32515_quantities_2026_11_22T00_00_00Z": 1,
        "campsites_32515_quantities_2026_11_23T00_00_00Z": 1,
        "date_1394": 1,
        "date_1395": 1,
        "count_80": 1,
        "date_1396": 1,
        "date_1397": 1,
        "price_321": 1,
        "campsites_32515_quantities_2026_11_30T00_00_00Z": 1,
        "campsites_32515_campsite_type": "STANDARD ELECTRIC",
        "campsites_32515_type_of_use": "Overnight",
        "campsites_32515_min_num_people": 1,
        "campsites_32515_max_num_people": 8,
        "rating_31": "Single",
        "campsites_32515_hide_external": false,
        "description_12": null,
        "campsites_32515_supplemental_camping": null,
        "id_48": "32538",
        "campsites_32538_site": "41",
        "campsites_32538_loop": "ALPINE RIDGE ",
        "id_49": "Site-Specific",
        "date_1398": "Reserved",
        "date_1399": "Reserved",
        "date_1400": "Reserved",
        "date_1401": "Reserved",
        "date_1402": "Reserved",
        "date_1403": "Reserved",
        "date_1404": "Reserved",
        "date_1405": "Available",
        "date_1406": "Available",
        "date_1407": "Available",
        "date_1408": "Available",
        "date_1409": "Available",
        "date_1410": "Available",
        "date_1411": "Available",
        "date_1412": "Available",
        "date_1413": "Available",
        "date_1414": "Available",
        "date_1415": "Available",
        "date_1416": "Available",
        "date_1417": "Available",
        "date_1418": "Available",
        "date_1419": "Reserved",
        "date_1420": "Reserved",
        "date_1421": "Reserved",
        "date_1422": "Reserved",
        "date_1423": "Reserved",
        "date_1424": "Available",
        "date_1425": "Available",
        "date_1426": "Available",
        "date_1427": "Available",
        "date_1428": 0,
        "date_1429": 0,
        "price_322": 0,
        "date_1430": 0,
        "date_1431": 0,
        "date_1432": 0,
        "date_1433": 0,
        "date_1434": 1,
        "date_1435": 1,
        "campsites_32538_quantities_2026_11_10T00_00_00Z": 1,
        "price_323": 1,
        "date_1436": 1,
        "date_1437": 1,
        "date_1438": 1,
        "price_324": 1,
        "date_1439": 1,
        "date_1440": 1,
        "campsites_32538_quantities_2026_11_18T00_00_00Z": 1,
        "count_81": 1,
        "date_1441": 1,
        "date_1442": 1,
        "date_1443": 0,
        "date_1444": 0,
        "date_1445": 0,
        "price_325": 0,
        "date_1446": 0,
        "price_326": 1,
        "price_327": 1,
        "date_1447": 1,
        "price_328": 1,
        "campsites_32538_campsite_type": "STANDARD ELECTRIC",
        "campsites_32538_type_of_use": "Overnight",
        "campsites_32538_min_num_people": 1,
        "campsites_32538_max_num_people": 8,
        "rating_32": "Single",
        "campsites_32538_hide_external": false,
        "description_13": null,
        "campsites_32538_supplemental_camping": null,
        "id_50": "32558",
        "campsites_32558_site": "05",
        "campsites_32558_loop": "ALPINE RIDGE ",
        "campsites_32558_campsite_reserve_type": "Site-Specific",
        "date_1448": "Closed",
        "date_1449": "Closed",
        "date_1450": "Closed",
        "date_1451": "Closed",
        "date_1452": "Closed",
        "date_1453": "Closed",
        "date_1454": "Closed",
        "date_1455": "Closed",
        "date_1456": "Closed",
        "date_1457": "Closed",
        "date_1458": "Closed",
        "date_1459": "Closed",
        "date_1460": "Closed",
        "date_1461": "Closed",
        "date_1462": "Closed",
        "date_1463": "Closed",
        "date_1464": "Closed",
        "date_1465": "Closed",
        "date_1466": "Closed",
        "date_1467": "Closed",
        "date_1468": "Closed",
        "date_1469": "Closed",
        "date_1470": "Closed",
        "date_1471": "Closed",
        "date_1472": "Closed",
        "date_1473": "Closed",
        "date_1474": "Closed",
        "date_1475": "Closed",
        "date_1476": "Closed",
        "date_1477": "Closed",
        "date_1478": 1,
        "date_1479": 1,
        "price_329": 1,
        "price_330": 1,
        "price_331": 1,
        "price_332": 1,
        "date_1480": 1,
        "date_1481": 1,
        "campsites_32558_quantities_2026_11_09T00_00_00Z": 1,
        "price_333": 1,
        "date_1482": 1,
        "campsites_32558_quantities_2026_11_12T00_00_00Z": 1,
        "date_1483": 1,
        "date_1484": 1,
        "price_334": 1,
        "date_1485": 1,
        "date_1486": 1,
        "date_1487": 1,
        "date_1488": 1,
        "date_1489": 1,
        "date_1490": 1,
        "date_1491": 1,
        "date_1492": 1,
        "price_335": 1,
        "date_1493": 1,
        "date_1494": 1,
        "date_1495": 1,
        "date_1496": 1,
        "price_336": 1,
        "date_1497": 1,
        "campsites_32558_campsite_type": "STANDARD ELECTRIC",
        "campsites_32558_type_of_use": "Overnight",
        "campsites_32558_min_num_people": 1,
        "campsites_32558_max_num_people": 8,
        "rating_33": "Single",
        "campsites_32558_hide_external": false,
        "description_14": null,
        "campsites_32558_supplemental_camping": null,
        "id_51": "32564",
        "campsites_32564_site": "21",
        "campsites_32564_loop": "ALPINE RIDGE ",
        "id_52": "Site-Specific",
        "date_1498": "Not Reservable",
        "date_1499": "Not Reservable",
        "date_1500": "Available",
        "date_1501": "Available",
        "date_1502": "Available",
        "date_1503": "Available",
        "date_1504": "Available",
        "date_1505": "Available",
        "date_1506": "Available",
        "date_1507": "Available",
        "date_1508": "Available",
        "date_1509": "Available",
        "date_1510": "Available",
        "date_1511": "Available",
        "date_1512": "Available",
        "date_1513": "Available",
        "date_1514": "Available",
        "date_1515": "Available",
        "date_1516": "Available",
        "date_1517": "Available",
        "date_1518": "Available",
        "date_1519": "Reserved",
        "date_1520": "Available",
        "date_1521": "Available",
        "date_1522": "Available",
        "date_1523": "Available",
        "date_1524": "Available",
        "date_1525": "Available",
        "date_1526": "Available",
        "date_1527": "Available",
        "date_1528": 1,
        "date_1529": 1,
        "date_1530": 1,
        "date_1531": 1,
        "date_1532": 1,
        "price_337": 1,
        "date_1533": 1,
        "date_1534": 1,
        "price_338": 1,
        "price_339": 1,
        "date_1535": 1,
        "date_1536": 1,
        "date_1537": 1,
        "date_1538": 1,
        "date_1539": 1,
        "price_340": 1,
        "date_1540": 1,
        "date_1541": 1,
        "date_1542": 1,
        "count_82": 1,
        "price_341": 1,
        "date_1543": 0,
        "date_1544": 1,
        "date_1545": 1,
        "date_1546": 1,
        "date_1547": 1,
        "date_1548": 1,
        "date_1549": 1,
        "date_1550": 1,
        "date_1551": 1,
        "campsites_32564_campsite_type": "STANDARD ELECTRIC",
        "campsites_32564_type_of_use": "Overnight",
        "campsites_32564_min_num_people": 1,
        "campsites_32564_max_num_people": 8,
        "rating_34": "Single",
        "campsites_32564_hide_external": false,
        "description_15": null,
        "campsites_32564_supplemental_camping": null,
        "id_53": "32565",
        "campsites_32565_site": "34",
        "campsites_32565_loop": "ALPINE RIDGE ",
        "campsites_32565_campsite_reserve_type": "Site-Specific",
        "date_1552": "Reserved",
        "date_1553": "Reserved",
        "date_1554": "Reserved",
        "date_1555": "Reserved",
        "date_1556": "Reserved",
        "date_1557": "Reserved",
        "date_1558": "Reserved",
        "date_1559": "Available",
        "date_1560": "Reserved",
        "date_1561": "Reserved",
        "date_1562": "Reserved",
        "date_1563": "Reserved",
        "date_1564": "Reserved",
        "date_1565": "Reserved",
        "date_1566": "Available",
        "date_1567": "Available",
        "date_1568": "Available",
        "date_1569": "Available",
        "date_1570": "Available",
        "date_1571": "Reserved",
        "date_1572": "Reserved",
        "date_1573": "Reserved",
        "date_1574": "Reserved",
        "date_1575": "Reserved",
        "date_1576": "Reserved",
        "date_1577": "Reserved",
        "date_1578": "Reserved",
        "date_1579": "Reserved",
        "date_1580": "Available",
        "date_1581": "Available",
        "price_342": 0,
        "count_83": 0,
        "date_1582": 0,
        "campsites_32565_quantities_2026_11_04T00_00_00Z": 0,
        "campsites_32565_quantities_2026_11_05T00_00_00Z": 0,
        "price_343": 0,
        "price_344": 0,
        "date_1583": 1,
        "price_345": 0,
        "date_1584": 0,
        "date_1585": 0,
        "count_84": 0,
        "date_1586": 0,
        "price_346": 0,
        "campsites_32565_quantities_2026_11_15T00_00_00Z": 1,
        "price_347": 1,
        "date_1587": 1,
        "date_1588": 1,
        "date_1589": 1,
        "price_348": 0,
        "campsites_32565_quantities_2026_11_21T00_00_00Z": 0,
        "date_1590": 0,
        "price_349": 0,
        "price_350": 0,
        "date_1591": 0,
        "date_1592": 0,
        "campsites_32565_quantities_2026_11_27T00_00_00Z": 0,
        "count_85": 0,
        "price_351": 1,
        "price_352": 1,
        "campsites_32565_campsite_type": "STANDARD ELECTRIC",
        "campsites_32565_type_of_use": "Overnight",
        "campsites_32565_min_num_people": 1,
        "campsites_32565_max_num_people": 8,
        "rating_35": "Single",
        "campsites_32565_hide_external": false,
        "description_16": null,
        "campsites_32565_supplemental_camping": null,
        "id_54": "32635",
        "id_55": "03",
        "campsites_32635_loop": "ALPINE RIDGE ",
        "id_56": "Site-Specific",
        "date_1593": "Closed",
        "date_1594": "Closed",
        "date_1595": "Closed",
        "date_1596": "Closed",
        "date_1597": "Closed",
        "date_1598": "Closed",
        "date_1599": "Closed",
        "date_1600": "Closed",
        "date_1601": "Closed",
        "date_1602": "Closed",
        "date_1603": "Closed",
        "date_1604": "Closed",
        "date_1605": "Closed",
        "date_1606": "Closed",
        "date_1607": "Closed",
        "date_1608": "Closed",
        "date_1609": "Closed",
        "date_1610": "Closed",
        "date_1611": "Closed",
        "date_1612": "Closed",
        "date_1613": "Closed",
        "date_1614": "Closed",
        "date_1615": "Closed",
        "date_1616": "Closed",
        "date_1617": "Closed",
        "date_1618": "Closed",
        "date_1619": "Closed",
        "date_1620": "Closed",
        "date_1621": "Closed",
        "date_1622": "Closed",
        "price_353": 1,
        "date_1623": 1,
        "price_354": 1,
        "price_355": 1,
        "count_86": 1,
        "price_356": 1,
        "price_357": 1,
        "date_1624": 1,
        "price_358": 1,
        "price_359": 1,
        "price_360": 1,
        "price_361": 1,
        "date_1625": 1,
        "price_362": 1,
        "campsites_32635_quantities_2026_11_15T00_00_00Z": 1,
        "date_1626": 1,
        "price_363": 1,
        "price_364": 1,
        "price_365": 1,
        "price_366": 1,
        "price_367": 1,
        "price_368": 1,
        "date_1627": 1,
        "date_1628": 1,
        "date_1629": 1,
        "date_1630": 1,
        "price_369": 1,
        "date_1631": 1,
        "price_370": 1,
        "price_371": 1,
        "campsites_32635_campsite_type": "STANDARD ELECTRIC",
        "campsites_32635_type_of_use": "Overnight",
        "campsites_32635_min_num_people": 1,
        "campsites_32635_max_num_people": 8,
        "rating_36": "Single",
        "campsites_32635_hide_external": false,
        "description_17": null,
        "campsites_32635_supplemental_camping": null,
        "id_57": "32740",
        "id_58": "22",
        "campsites_32740_loop": "ALPINE RIDGE ",
        "id_59": "Site-Specific",
        "date_1632": "Not Reservable",
        "date_1633": "Not Reservable",
        "date_1634": "Available",
        "date_1635": "Available",
        "date_1636": "Available",
        "date_1637": "Available",
        "date_1638": "Available",
        "date_1639": "Available",
        "date_1640": "Available",
        "date_1641": "Available",
        "date_1642": "Available",
        "date_1643": "Available",
        "date_1644": "Available",
        "date_1645": "Available",
        "date_1646": "Available",
        "date_1647": "Available",
        "date_1648": "Available",
        "date_1649": "Available",
        "date_1650": "Available",
        "date_1651": "Available",
        "date_1652": "Available",
        "date_1653": "Reserved",
        "date_1654": "Available",
        "date_1655": "Available",
        "date_1656": "Reserved",
        "date_1657": "Reserved",
        "date_1658": "Reserved",
        "date_1659": "Reserved",
        "date_1660": "Available",
        "date_1661": "Available",
        "date_1662": 1,
        "date_1663": 1,
        "date_1664": 1,
        "date_1665": 1,
        "date_1666": 1,
        "date_1667": 1,
        "date_1668": 1,
        "date_1669": 1,
        "date_1670": 1,
        "date_1671": 1,
        "date_1672": 1,
        "date_1673": 1,
        "date_1674": 1,
        "price_372": 1,
        "date_1675": 1,
        "date_1676": 1,
        "date_1677": 1,
        "date_1678": 1,
        "date_1679": 1,
        "date_1680": 1,
        "date_1681": 1,
        "date_1682": 0,
        "date_1683": 1,
        "date_1684": 1,
        "price_373": 0,
        "date_1685": 0,
        "date_1686": 0,
        "date_1687": 0,
        "date_1688": 1,
        "date_1689": 1,
        "campsites_32740_campsite_type": "STANDARD ELECTRIC",
        "campsites_32740_type_of_use": "Overnight",
        "campsites_32740_min_num_people": 1,
        "campsites_32740_max_num_people": 8,
        "rating_37": "Single",
        "campsites_32740_hide_external": false,
        "campsites_32740_campsite_rules": null,
        "campsites_32740_supplemental_camping": null,
        "id_60": "32745",
        "campsites_32745_site": "06",
        "campsites_32745_loop": "ALPINE RIDGE ",
        "id_61": "Site-Specific",
        "date_1690": "Closed",
        "date_1691": "Closed",
        "date_1692": "Closed",
        "date_1693": "Closed",
        "date_1694": "Closed",
        "date_1695": "Closed",
        "date_1696": "Closed",
        "date_1697": "Closed",
        "date_1698": "Closed",
        "date_1699": "Closed",
        "date_1700": "Closed",
        "date_1701": "Closed",
        "date_1702": "Closed",
        "date_1703": "Closed",
        "date_1704": "Closed",
        "date_1705": "Closed",
        "date_1706": "Closed",
        "date_1707": "Closed",
        "date_1708": "Closed",
        "date_1709": "Closed",
        "date_1710": "Closed",
        "date_1711": "Closed",
        "date_1712": "Closed",
        "date_1713": "Closed",
        "date_1714": "Closed",
        "date_1715": "Closed",
        "date_1716": "Closed",
        "date_1717": "Closed",
        "date_1718": "Closed",
        "date_1719": "Closed",
        "price_374": 1,
        "date_1720": 1,
        "date_1721": 1,
        "price_375": 1,
        "price_376": 1,
        "date_1722": 1,
        "date_1723": 1,
        "price_377": 1,
        "date_1724": 1,
        "date_1725": 1,
        "price_378": 1,
        "date_1726": 1,
        "price_379": 1,
        "price_380": 1,
        "price_381": 1,
        "price_382": 1,
        "price_383": 1,
        "price_384": 1,
        "price_385": 1,
        "date_1727": 1,
        "price_386": 1,
        "count_87": 1,
        "date_1728": 1,
        "price_387": 1,
        "price_388": 1,
        "count_88": 1,
        "price_389": 1,
        "price_390": 1,
        "date_1729": 1,
        "price_391": 1,
        "campsites_32745_campsite_type": "STANDARD ELECTRIC",
        "campsites_32745_type_of_use": "Overnight",
        "campsites_32745_min_num_people": 1,
        "campsites_32745_max_num_people": 8,
        "rating_38": "Single",
        "campsites_32745_hide_external": false,
        "description_18": null,
        "campsites_32745_supplemental_camping": null,
        "id_62": "32775",
        "id_63": "30",
        "campsites_32775_loop": "ALPINE RIDGE ",
        "campsites_32775_campsite_reserve_type": "Site-Specific",
        "date_1730": "Reserved",
        "date_1731": "Reserved",
        "date_1732": "Reserved",
        "date_1733": "Reserved",
        "date_1734": "Reserved",
        "date_1735": "Reserved",
        "date_1736": "Reserved",
        "date_1737": "Reserved",
        "date_1738": "Reserved",
        "date_1739": "Reserved",
        "date_1740": "Reserved",
        "date_1741": "Reserved",
        "date_1742": "Reserved",
        "date_1743": "Reserved",
        "date_1744": "Reserved",
        "date_1745": "Reserved",
        "date_1746": "Reserved",
        "date_1747": "Reserved",
        "date_1748": "Reserved",
        "date_1749": "Reserved",
        "date_1750": "Reserved",
        "date_1751": "Reserved",
        "date_1752": "Reserved",
        "date_1753": "Reserved",
        "date_1754": "Reserved",
        "date_1755": "Reserved",
        "date_1756": "Reserved",
        "date_1757": "Reserved",
        "date_1758": "Available",
        "date_1759": "Available",
        "price_392": 0,
        "date_1760": 0,
        "price_393": 0,
        "date_1761": 0,
        "campsites_32775_quantities_2026_11_05T00_00_00Z": 0,
        "date_1762": 0,
        "price_394": 0,
        "price_395": 0,
        "date_1763": 0,
        "price_396": 0,
        "price_397": 0,
        "price_398": 0,
        "date_1764": 0,
        "date_1765": 0,
        "date_1766": 0,
        "price_399": 0,
        "price_400": 0,
        "price_401": 0,
        "date_1767": 0,
        "date_1768": 0,
        "date_1769": 0,
        "date_1770": 0,
        "date_1771": 0,
        "price_402": 0,
        "price_403": 0,
        "price_404": 0,
        "date_1772": 0,
        "date_1773": 0,
        "date_1774": 1,
        "price_405": 1,
        "campsites_32775_campsite_type": "STANDARD ELECTRIC",
        "campsites_32775_type_of_use": "Overnight",
        "campsites_32775_min_num_people": 1,
        "campsites_32775_max_num_people": 8,
        "rating_39": "Single",
        "campsites_32775_hide_external": false,
        "description_19": null,
        "campsites_32775_supplemental_camping": null,
        "id_64": "32777",
        "id_65": "13",
        "campsites_32777_loop": "ALPINE RIDGE ",
        "id_66": "Site-Specific",
        "date_1775": "Closed",
        "date_1776": "Closed",
        "date_1777": "Closed",
        "date_1778": "Closed",
        "date_1779": "Closed",
        "date_1780": "Closed",
        "date_1781": "Closed",
        "date_1782": "Closed",
        "date_1783": "Closed",
        "date_1784": "Closed",
        "date_1785": "Closed",
        "date_1786": "Closed",
        "date_1787": "Closed",
        "date_1788": "Closed",
        "date_1789": "Closed",
        "date_1790": "Closed",
        "date_1791": "Closed",
        "date_1792": "Closed",
        "date_1793": "Closed",
        "date_1794": "Closed",
        "date_1795": "Closed",
        "date_1796": "Closed",
        "date_1797": "Closed",
        "date_1798": "Closed",
        "date_1799": "Closed",
        "date_1800": "Closed",
        "date_1801": "Closed",
        "date_1802": "Closed",
        "date_1803": "Closed",
        "date_1804": "Closed",
        "price_406": 1,
        "date_1805": 1,
        "price_407": 1,
        "date_1806": 1,
        "price_408": 1,
        "date_1807": 1,
        "date_1808": 1,
        "price_409": 1,
        "price_410": 1,
        "date_1809": 1,
        "price_411": 1,
        "date_1810": 1,
        "price_412": 1,
        "date_1811": 1,
        "price_413": 1,
        "date_1812": 1,
        "date_1813": 1,
        "date_1814": 1,
        "date_1815": 1,
        "price_414": 1,
        "price_415": 1,
        "date_1816": 1,
        "date_1817": 1,
        "price_416": 1,
        "price_417": 1,
        "price_418": 1,
        "date_1818": 1,
        "price_419": 1,
        "date_1819": 1,
        "price_420": 1,
        "campsites_32777_campsite_type": "STANDARD ELECTRIC",
        "campsites_32777_type_of_use": "Overnight",
        "campsites_32777_min_num_people": 1,
        "campsites_32777_max_num_people": 8,
        "rating_40": "Single",
        "campsites_32777_hide_external": false,
        "description_20": null,
        "campsites_32777_supplemental_camping": null,
        "id_67": "32785",
        "campsites_32785_site": "27",
        "campsites_32785_loop": "ALPINE RIDGE ",
        "campsites_32785_campsite_reserve_type": "Site-Specific",
        "date_1820": "Reserved",
        "date_1821": "Reserved",
        "date_1822": "Reserved",
        "date_1823": "Reserved",
        "date_1824": "Reserved",
        "date_1825": "Reserved",
        "date_1826": "Reserved",
        "date_1827": "Reserved",
        "date_1828": "Reserved",
        "date_1829": "Reserved",
        "date_1830": "Reserved",
        "date_1831": "Reserved",
        "date_1832": "Reserved",
        "date_1833": "Reserved",
        "date_1834": "Reserved",
        "date_1835": "Reserved",
        "date_1836": "Reserved",
        "date_1837": "Reserved",
        "date_1838": "Reserved",
        "date_1839": "Reserved",
        "date_1840": "Reserved",
        "date_1841": "Reserved",
        "date_1842": "Reserved",
        "date_1843": "Reserved",
        "date_1844": "Available",
        "date_1845": "Available",
        "date_1846": "Available",
        "date_1847": "Available",
        "date_1848": "Available",
        "date_1849": "Available",
        "price_421": 0,
        "price_422": 0,
        "date_1850": 0,
        "date_1851": 0,
        "date_1852": 0,
        "price_423": 0,
        "price_424": 0,
        "date_1853": 0,
        "date_1854": 0,
        "price_425": 0,
        "date_1855": 0,
        "date_1856": 0,
        "date_1857": 0,
        "price_426": 0,
        "price_427": 0,
        "date_1858": 0,
        "price_428": 0,
        "price_429": 0,
        "price_430": 0,
        "price_431": 0,
        "price_432": 0,
        "price_433": 0,
        "date_1859": 0,
        "campsites_32785_quantities_2026_11_24T00_00_00Z": 0,
        "price_434": 1,
        "price_435": 1,
        "date_1860": 1,
        "date_1861": 1,
        "price_436": 1,
        "price_437": 1,
        "campsites_32785_campsite_type": "STANDARD ELECTRIC",
        "campsites_32785_type_of_use": "Overnight",
        "campsites_32785_min_num_people": 1,
        "campsites_32785_max_num_people": 8,
        "rating_41": "Single",
        "campsites_32785_hide_external": false,
        "description_21": null,
        "campsites_32785_supplemental_camping": null,
        "id_68": "32804",
        "campsites_32804_site": "40",
        "campsites_32804_loop": "ALPINE RIDGE ",
        "campsites_32804_campsite_reserve_type": "Site-Specific",
        "date_1862": "Reserved",
        "date_1863": "Reserved",
        "date_1864": "Reserved",
        "date_1865": "Reserved",
        "date_1866": "Reserved",
        "date_1867": "Reserved",
        "date_1868": "Reserved",
        "date_1869": "Reserved",
        "date_1870": "Reserved",
        "date_1871": "Reserved",
        "date_1872": "Reserved",
        "date_1873": "Reserved",
        "date_1874": "Reserved",
        "date_1875": "Reserved",
        "date_1876": "Available",
        "date_1877": "Available",
        "date_1878": "Available",
        "date_1879": "Available",
        "date_1880": "Available",
        "date_1881": "Available",
        "date_1882": "Available",
        "date_1883": "Available",
        "date_1884": "Available",
        "date_1885": "Available",
        "date_1886": "Reserved",
        "date_1887": "Reserved",
        "date_1888": "Reserved",
        "date_1889": "Reserved",
        "date_1890": "Available",
        "date_1891": "Available",
        "date_1892": 0,
        "date_1893": 0,
        "date_1894": 0,
        "date_1895": 0,
        "date_1896": 0,
        "price_438": 0,
        "price_439": 0,
        "date_1897": 0,
        "price_440": 0,
        "date_1898": 0,
        "date_1899": 0,
        "date_1900": 0,
        "price_441": 0,
        "date_1901": 0,
        "price_442": 1,
        "price_443": 1,
        "date_1902": 1,
        "date_1903": 1,
        "date_1904": 1,
        "date_1905": 1,
        "price_444": 1,
        "date_1906": 1,
        "date_1907": 1,
        "price_445": 1,
        "date_1908": 0,
        "date_1909": 0,
        "date_1910": 0,
        "date_1911": 0,
        "date_1912": 1,
        "price_446": 1,
        "campsites_32804_campsite_type": "STANDARD ELECTRIC",
        "campsites_32804_type_of_use": "Overnight",
        "campsites_32804_min_num_people": 1,
        "campsites_32804_max_num_people": 8,
        "rating_42": "Single",
        "campsites_32804_hide_external": false,
        "description_22": null,
        "campsites_32804_supplemental_camping": null,
        "id_69": "32890",
        "campsites_32890_site": "11",
        "campsites_32890_loop": "ALPINE RIDGE ",
        "campsites_32890_campsite_reserve_type": "Site-Specific",
        "date_1913": "Closed",
        "date_1914": "Closed",
        "date_1915": "Closed",
        "date_1916": "Closed",
        "date_1917": "Closed",
        "date_1918": "Closed",
        "date_1919": "Closed",
        "date_1920": "Closed",
        "date_1921": "Closed",
        "date_1922": "Closed",
        "date_1923": "Closed",
        "date_1924": "Closed",
        "date_1925": "Closed",
        "date_1926": "Closed",
        "date_1927": "Closed",
        "date_1928": "Closed",
        "date_1929": "Closed",
        "date_1930": "Closed",
        "date_1931": "Closed",
        "date_1932": "Closed",
        "date_1933": "Closed",
        "date_1934": "Closed",
        "date_1935": "Closed",
        "date_1936": "Closed",
        "date_1937": "Closed",
        "date_1938": "Closed",
        "date_1939": "Closed",
        "date_1940": "Closed",
        "date_1941": "Closed",
        "date_1942": "Closed",
        "date_1943": 1,
        "price_447": 1,
        "price_448": 1,
        "price_449": 1,
        "price_450": 1,
        "date_1944": 1,
        "date_1945": 1,
        "price_451": 1,
        "price_452": 1,
        "price_453": 1,
        "price_454": 1,
        "price_455": 1,
        "date_1946": 1,
        "price_456": 1,
        "date_1947": 1,
        "date_1948": 1,
        "price_457": 1,
        "date_1949": 1,
        "price_458": 1,
        "price_459": 1,
        "count_89": 1,
        "date_1950": 1,
        "date_1951": 1,
        "date_1952": 1,
        "date_1953": 1,
        "date_1954": 1,
        "price_460": 1,
        "price_461": 1,
        "price_462": 1,
        "price_463": 1,
        "campsites_32890_campsite_type": "STANDARD ELECTRIC",
        "campsites_32890_type_of_use": "Overnight",
        "campsites_32890_min_num_people": 1,
        "campsites_32890_max_num_people": 8,
        "rating_43": "Single",
        "campsites_32890_hide_external": false,
        "description_23": null,
        "campsites_32890_supplemental_camping": null,
        "id_70": "32906",
        "id_71": "45",
        "campsites_32906_loop": "ALPINE RIDGE ",
        "id_72": "Site-Specific",
        "date_1955": "Not Reservable",
        "date_1956": "Not Reservable",
        "date_1957": "Available",
        "date_1958": "Available",
        "date_1959": "Available",
        "date_1960": "Reserved",
        "date_1961": "Reserved",
        "date_1962": "Reserved",
        "date_1963": "Reserved",
        "date_1964": "Reserved",
        "date_1965": "Reserved",
        "date_1966": "Reserved",
        "date_1967": "Reserved",
        "date_1968": "Reserved",
        "date_1969": "Reserved",
        "date_1970": "Reserved",
        "date_1971": "Reserved",
        "date_1972": "Reserved",
        "date_1973": "Reserved",
        "date_1974": "Available",
        "date_1975": "Available",
        "date_1976": "Available",
        "date_1977": "Available",
        "date_1978": "Available",
        "date_1979": "Available",
        "date_1980": "Available",
        "date_1981": "Available",
        "date_1982": "Available",
        "date_1983": "Available",
        "date_1984": "Available",
        "price_464": 1,
        "price_465": 1,
        "price_466": 1,
        "price_467": 1,
        "date_1985": 1,
        "price_468": 0,
        "date_1986": 0,
        "date_1987": 0,
        "date_1988": 0,
        "date_1989": 0,
        "date_1990": 0,
        "price_469": 0,
        "price_470": 0,
        "date_1991": 0,
        "price_471": 0,
        "price_472": 0,
        "date_1992": 0,
        "date_1993": 0,
        "price_473": 0,
        "date_1994": 1,
        "date_1995": 1,
        "price_474": 1,
        "price_475": 1,
        "price_476": 1,
        "price_477": 1,
        "price_478": 1,
        "price_479": 1,
        "date_1996": 1,
        "price_480": 1,
        "date_1997": 1,
        "campsites_32906_campsite_type": "STANDARD ELECTRIC",
        "campsites_32906_type_of_use": "Overnight",
        "campsites_32906_min_num_people": 1,
        "campsites_32906_max_num_people": 8,
        "rating_44": "Single",
        "campsites_32906_hide_external": false,
        "description_24": null,
        "campsites_32906_supplemental_camping": null,
        "id_73": "32929",
        "campsites_32929_site": "10",
        "campsites_32929_loop": "ALPINE RIDGE ",
        "campsites_32929_campsite_reserve_type": "Site-Specific",
        "date_1998": "Closed",
        "date_1999": "Closed",
        "date_2000": "Closed",
        "date_2001": "Closed",
        "date_2002": "Closed",
        "date_2003": "Closed",
        "date_2004": "Closed",
        "date_2005": "Closed",
        "date_2006": "Closed",
        "date_2007": "Closed",
        "date_2008": "Closed",
        "date_2009": "Closed",
        "date_2010": "Closed",
        "date_2011": "Closed",
        "date_2012": "Closed",
        "date_2013": "Closed",
        "date_2014": "Closed",
        "date_2015": "Closed",
        "date_2016": "Closed",
        "date_2017": "Closed",
        "date_2018": "Closed",
        "date_2019": "Closed",
        "date_2020": "Closed",
        "date_2021": "Closed",
        "date_2022": "Closed",
        "date_2023": "Closed",
        "date_2024": "Closed",
        "date_2025": "Closed",
        "date_2026": "Closed",
        "date_2027": "Closed",
        "price_481": 1,
        "price_482": 1,
        "price_483": 1,
        "count_90": 1,
        "price_484": 1,
        "count_91": 1,
        "price_485": 1,
        "price_486": 1,
        "price_487": 1,
        "price_488": 1,
        "price_489": 1,
        "price_490": 1,
        "price_491": 1,
        "price_492": 1,
        "price_493": 1,
        "price_494": 1,
        "price_495": 1,
        "price_496": 1,
        "price_497": 1,
        "price_498": 1,
        "price_499": 1,
        "price_500": 1,
        "price_501": 1,
        "price_502": 1,
        "price_503": 1,
        "price_504": 1,
        "price_505": 1,
        "price_506": 1,
        "price_507": 1,
        "price_508": 1,
        "campsites_32929_campsite_type": "STANDARD ELECTRIC",
        "campsites_32929_type_of_use": "Overnight",
        "campsites_32929_min_num_people": 1,
        "campsites_32929_max_num_people": 8,
        "rating_45": "Single",
        "campsites_32929_hide_external": false,
        "campsites_32929_campsite_rules": null,
        "campsites_32929_supplemental_camping": null,
        "id_74": "32939",
        "campsites_32939_site": "44",
        "campsites_32939_loop": "ALPINE RIDGE ",
        "id_75": "Site-Specific",
        "date_2028": "Reserved",
        "date_2029": "Reserved",
        "date_2030": "Reserved",
        "date_2031": "Reserved",
        "date_2032": "Reserved",
        "date_2033": "Reserved",
        "date_2034": "Reserved",
        "date_2035": "Available",
        "date_2036": "Available",
        "date_2037": "Available",
        "date_2038": "Available",
        "date_2039": "Available",
        "date_2040": "Available",
        "date_2041": "Available",
        "date_2042": "Available",
        "date_2043": "Available",
        "date_2044": "Available",
        "date_2045": "Available",
        "date_2046": "Available",
        "date_2047": "Available",
        "date_2048": "Available",
        "date_2049": "Reserved",
        "date_2050": "Reserved",
        "date_2051": "Reserved",
        "date_2052": "Reserved",
        "date_2053": "Reserved",
        "date_2054": "Available",
        "date_2055": "Available",
        "date_2056": "Available",
        "date_2057": "Available",
        "price_509": 0,
        "price_510": 0,
        "date_2058": 0,
        "price_511": 0,
        "date_2059": 0,
        "date_2060": 0,
        "price_512": 0,
        "date_2061": 1,
        "price_513": 1,
        "date_2062": 1,
        "price_514": 1,
        "count_92": 1,
        "campsites_32939_quantities_2026_11_13T00_00_00Z": 1,
        "date_2063": 1,
        "price_515": 1,
        "price_516": 1,
        "date_2064": 1,
        "date_2065": 1,
        "date_2066": 1,
        "price_517": 1,
        "date_2067": 1,
        "date_2068": 0,
        "price_518": 0,
        "price_519": 0,
        "price_520": 0,
        "date_2069": 0,
        "date_2070": 1,
        "date_2071": 1,
        "date_2072": 1,
        "date_2073": 1,
        "campsites_32939_campsite_type": "STANDARD ELECTRIC",
        "campsites_32939_type_of_use": "Overnight",
        "campsites_32939_min_num_people": 1,
        "campsites_32939_max_num_people": 8,
        "rating_46": "Single",
        "campsites_32939_hide_external": false,
        "description_25": null,
        "campsites_32939_supplemental_camping": null,
        "id_76": "32971",
        "id_77": "48",
        "campsites_32971_loop": "ALPINE RIDGE ",
        "id_78": "Site-Specific",
        "date_2074": "Not Reservable",
        "date_2075": "Not Reservable",
        "date_2076": "Available",
        "date_2077": "Available",
        "date_2078": "Available",
        "date_2079": "Available",
        "date_2080": "Available",
        "date_2081": "Available",
        "date_2082": "Available",
        "date_2083": "Available",
        "date_2084": "Available",
        "date_2085": "Available",
        "date_2086": "Reserved",
        "date_2087": "Reserved",
        "date_2088": "Reserved",
        "date_2089": "Reserved",
        "date_2090": "Reserved",
        "date_2091": "Reserved",
        "date_2092": "Reserved",
        "date_2093": "Reserved",
        "date_2094": "Reserved",
        "date_2095": "Reserved",
        "date_2096": "Reserved",
        "date_2097": "Reserved",
        "date_2098": "Reserved",
        "date_2099": "Reserved",
        "date_2100": "Reserved",
        "date_2101": "Reserved",
        "date_2102": "Reserved",
        "date_2103": "Available",
        "date_2104": 1,
        "date_2105": 1,
        "price_521": 1,
        "date_2106": 1,
        "date_2107": 1,
        "price_522": 1,
        "price_523": 1,
        "date_2108": 1,
        "price_524": 1,
        "price_525": 1,
        "price_526": 1,
        "price_527": 1,
        "price_528": 0,
        "price_529": 0,
        "date_2109": 0,
        "price_530": 0,
        "date_2110": 0,
        "price_531": 0,
        "date_2111": 0,
        "count_93": 0,
        "date_2112": 0,
        "price_532": 0,
        "price_533": 0,
        "date_2113": 0,
        "price_534": 0,
        "price_535": 0,
        "date_2114": 0,
        "date_2115": 0,
        "price_536": 0,
        "price_537": 1,
        "campsites_32971_campsite_type": "STANDARD ELECTRIC",
        "campsites_32971_type_of_use": "Overnight",
        "campsites_32971_min_num_people": 1,
        "campsites_32971_max_num_people": 8,
        "rating_47": "Single",
        "campsites_32971_hide_external": false,
        "description_26": null,
        "campsites_32971_supplemental_camping": null,
        "id_79": "32982",
        "id_80": "35",
        "campsites_32982_loop": "ALPINE RIDGE ",
        "campsites_32982_campsite_reserve_type": "Site-Specific",
        "date_2116": "Reserved",
        "date_2117": "Not Reservable",
        "date_2118": "Available",
        "date_2119": "Available",
        "date_2120": "Available",
        "date_2121": "Available",
        "date_2122": "Available",
        "date_2123": "Available",
        "date_2124": "Available",
        "date_2125": "Available",
        "date_2126": "Available",
        "date_2127": "Available",
        "date_2128": "Available",
        "date_2129": "Available",
        "date_2130": "Available",
        "date_2131": "Available",
        "date_2132": "Available",
        "date_2133": "Available",
        "date_2134": "Available",
        "date_2135": "Available",
        "date_2136": "Available",
        "date_2137": "Reserved",
        "date_2138": "Reserved",
        "date_2139": "Reserved",
        "date_2140": "Reserved",
        "date_2141": "Reserved",
        "date_2142": "Reserved",
        "date_2143": "Reserved",
        "date_2144": "Available",
        "date_2145": "Available",
        "date_2146": 0,
        "price_538": 1,
        "price_539": 1,
        "price_540": 1,
        "price_541": 1,
        "price_542": 1,
        "price_543": 1,
        "price_544": 1,
        "campsites_32982_quantities_2026_11_09T00_00_00Z": 1,
        "date_2147": 1,
        "price_545": 1,
        "price_546": 1,
        "price_547": 1,
        "price_548": 1,
        "price_549": 1,
        "date_2148": 1,
        "price_550": 1,
        "campsites_32982_quantities_2026_11_18T00_00_00Z": 1,
        "price_551": 1,
        "price_552": 1,
        "price_553": 1,
        "price_554": 0,
        "date_2149": 0,
        "price_555": 0,
        "price_556": 0,
        "price_557": 0,
        "price_558": 0,
        "price_559": 0,
        "price_560": 1,
        "price_561": 1,
        "campsites_32982_campsite_type": "STANDARD ELECTRIC",
        "campsites_32982_type_of_use": "Overnight",
        "campsites_32982_min_num_people": 1,
        "campsites_32982_max_num_people": 8,
        "rating_48": "Single",
        "campsites_32982_hide_external": false,
        "campsites_32982_campsite_rules": null,
        "campsites_32982_supplemental_camping": null,
        "count_94": 48
      }
    ],
    "ok": true
  },
  {
    "id": "e_6aeaeaa3be56",
    "function": "detail_e_6aeaeaa3be56",
    "origin": "https://www.recreation.gov",
    "template": "/api/media/public/asset/{path_5}",
    "semantics": "detail",
    "response_format": "json",
    "arguments": [
      233415
    ],
    "row_count": 7,
    "rows": [
      {
        "count": 3003205,
        "date": "2020-10-23T14:02:05Z",
        "credits": "USACE",
        "description": "Camping",
        "entity": "233415_asset",
        "id": "233415",
        "entity_type": "asset",
        "height": "525",
        "is_deactivated": false,
        "is_gallery": true,
        "is_optimized": true,
        "is_preview": false,
        "is_primary": false,
        "is_public": true,
        "is_virtual_tour": false,
        "id_2": "44a0c31f-6676-4b4f-bee9-085caca1ccfe",
        "media_type": "",
        "mime_type": "image/jpeg",
        "optimized_height": 525,
        "count_2": 700,
        "position": 4,
        "status": "",
        "description_2": "",
        "tenant_id": "",
        "title": "Campsites",
        "date_2": "2025-10-15T05:43:17Z",
        "uploaded_file_name": "top-loop-1.jpg",
        "url": "https://cdn.recreation.gov/public/2020/10/23/14/02/233415_db403de5-03a1-42c6-9935-74d4b2b708bd_700.webp",
        "url_2": "https://cdn.recreation.gov/public/2020/10/23/14/02/233415_db403de5-03a1-42c6-9935-74d4b2b708bd_1400.webp",
        "width": "700"
      },
      {
        "count": 2201699,
        "date": "2020-10-23T14:00:55Z",
        "credits": "USACE",
        "description": "Camping",
        "entity": "233415_asset",
        "id": "233415",
        "entity_type": "asset",
        "height": "525",
        "is_deactivated": false,
        "is_gallery": true,
        "is_optimized": true,
        "is_preview": false,
        "is_primary": false,
        "is_public": true,
        "is_virtual_tour": false,
        "id_2": "a90e3d11-a8f8-40ba-81e7-89d27ad26d6c",
        "media_type": "",
        "mime_type": "image/jpeg",
        "optimized_height": 525,
        "count_2": 700,
        "position": 3,
        "status": "",
        "description_2": "",
        "tenant_id": "",
        "title": "Alpine Ridge",
        "date_2": "2025-10-12T14:40:52Z",
        "uploaded_file_name": "lower-loop.jpg",
        "url": "https://cdn.recreation.gov/public/2020/10/23/14/00/233415_61022e5a-4ba2-455e-ac7d-dee14f876b74_700.webp",
        "url_2": "https://cdn.recreation.gov/public/2020/10/23/14/00/233415_61022e5a-4ba2-455e-ac7d-dee14f876b74_1400.webp",
        "width": "700"
      },
      {
        "count": 2666872,
        "date": "2020-10-23T14:00:04Z",
        "credits": "USACE",
        "description": "Camping",
        "entity": "233415_asset",
        "id": "233415",
        "entity_type": "asset",
        "height": "525",
        "is_deactivated": false,
        "is_gallery": true,
        "is_optimized": true,
        "is_preview": false,
        "is_primary": false,
        "is_public": true,
        "is_virtual_tour": false,
        "id_2": "e1c336ad-c2ac-41d0-a3ed-437a7accb521",
        "media_type": "",
        "mime_type": "image/jpeg",
        "optimized_height": 525,
        "count_2": 700,
        "position": 2,
        "status": "",
        "description_2": "",
        "tenant_id": "",
        "title": "Camping",
        "date_2": "2025-10-17T07:41:45Z",
        "uploaded_file_name": "lower-loop-2.jpg",
        "url": "https://cdn.recreation.gov/public/2020/10/23/13/59/233415_aa3dd8a2-bcaa-4ef1-8107-170c2144ce9f_700.webp",
        "url_2": "https://cdn.recreation.gov/public/2020/10/23/13/59/233415_aa3dd8a2-bcaa-4ef1-8107-170c2144ce9f_1400.webp",
        "width": "700"
      }
    ],
    "ok": true
  },
  {
    "id": "e_6b17058e490f",
    "function": "search_e_6b17058e490f",
    "origin": "https://www.recreation.gov",
    "template": "/api/search/campsites?fq={fq}&include_non_site_specific_campsites={include_non_site_specific_campsites}&size={size}&start={start}",
    "semantics": "search",
    "response_format": "json",
    "arguments": [
      "asset_id:233415",
      true,
      1000,
      0
    ],
    "row_count": 48,
    "rows": [
      {
        "accessible": "false",
        "count": 3,
        "id": "233415",
        "title": "ALPINE RIDGE",
        "asset_type": "Campground",
        "attributes": [
          {
            "attribute_category": "site_details",
            "attribute_id": 0,
            "attribute_name": "Condition Rating",
            "attribute_value": "Good"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 11,
            "attribute_name": "Checkin Time",
            "attribute_value": "3:00 PM"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 77,
            "attribute_name": "Shade",
            "attribute_value": "Yes"
          }
        ],
        "rating": 5,
        "id_2": "32515",
        "campsite_reserve_type": "Site-Specific",
        "campsite_status": "Open",
        "city": "Amity",
        "country_code": "United States",
        "fee_templates_Off_Peak": "Off PeakSTANDARD ELECTRIC",
        "price": "PeakSTANDARD ELECTRIC",
        "price_2": "TransitionSTANDARD ELECTRIC",
        "fee_templates_Walk_In": "Walk InSTANDARD ELECTRIC",
        "latitude": "34.25968600000000",
        "longitude": "-93.23197200000000",
        "loop": "ALPINE RIDGE ",
        "title_2": "01",
        "notices": [
          {
            "text": "All sites Max Amps 50 - 20 feet to electricity.",
            "type": "warning"
          }
        ],
        "rating_2": 2,
        "id_3": "130",
        "org_name": "US Army Corps of Engineers",
        "id_4": "233415",
        "title_3": "ALPINE RIDGE",
        "parent_asset_type": "campground",
        "permitted_equipment": [
          {
            "equipment_name": "Tent",
            "max_length": 47
          },
          {
            "equipment_name": "RV",
            "max_length": 47
          },
          {
            "equipment_name": "Trailer",
            "max_length": 47
          }
        ],
        "url": "https://cdn.recreation.gov/public/2019/02/11/22/14/32515_b97f82d9-36b4-4d15-a43b-123c07fed4c1_700.webp",
        "price_3": 24,
        "price_4": 24,
        "price_5": "night",
        "price_6": [
          {
            "end_date": "2020-09-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Peak Season",
            "season_type": "Peak",
            "start_date": "2020-05-01T00:00:00Z"
          },
          {
            "end_date": "2020-11-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2020-10-01T00:00:00Z"
          },
          {
            "end_date": "2021-04-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2021-03-01T00:00:00Z"
          }
        ],
        "reservable": true,
        "state_code": "Arkansas",
        "type": "STANDARD ELECTRIC",
        "type_of_use": "Overnight"
      },
      {
        "accessible": "false",
        "count": 2,
        "id": "233415",
        "title": "ALPINE RIDGE",
        "asset_type": "Campground",
        "attributes": [
          {
            "attribute_category": "site_details",
            "attribute_id": 56,
            "attribute_name": "Min Num of People",
            "attribute_value": "1"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 9,
            "attribute_name": "Campfire Allowed",
            "attribute_value": "Yes"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 0,
            "attribute_name": "Water Hookup",
            "attribute_value": "Yes"
          }
        ],
        "rating": 4.5,
        "id_2": "32133",
        "campsite_reserve_type": "Site-Specific",
        "campsite_status": "Open",
        "city": "Amity",
        "country_code": "United States",
        "fee_templates_Off_Peak": "Off PeakSTANDARD ELECTRIC",
        "price": "PeakSTANDARD ELECTRIC",
        "price_2": "TransitionSTANDARD ELECTRIC",
        "fee_templates_Walk_In": "Walk InSTANDARD ELECTRIC",
        "latitude": "34.25989300000000",
        "longitude": "-93.23174400000001",
        "loop": "ALPINE RIDGE ",
        "title_2": "02",
        "notices": [
          {
            "text": "All sites Max Amps 50 - 20 feet to electricity.",
            "type": "warning"
          }
        ],
        "rating_2": 2,
        "id_3": "130",
        "org_name": "US Army Corps of Engineers",
        "id_4": "233415",
        "title_3": "ALPINE RIDGE",
        "parent_asset_type": "campground",
        "permitted_equipment": [
          {
            "equipment_name": "Tent",
            "max_length": 50
          },
          {
            "equipment_name": "RV",
            "max_length": 45
          },
          {
            "equipment_name": "Trailer",
            "max_length": 45
          }
        ],
        "url": "https://cdn.recreation.gov/public/2019/02/11/22/16/32133_912946e3-8319-4195-98fa-8f7872d8f990_700.webp",
        "price_3": 24,
        "price_4": 24,
        "price_5": "night",
        "price_6": [
          {
            "end_date": "2020-09-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Peak Season",
            "season_type": "Peak",
            "start_date": "2020-05-01T00:00:00Z"
          },
          {
            "end_date": "2020-11-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2020-10-01T00:00:00Z"
          },
          {
            "end_date": "2021-04-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2021-03-01T00:00:00Z"
          }
        ],
        "reservable": true,
        "state_code": "Arkansas",
        "type": "STANDARD ELECTRIC",
        "type_of_use": "Overnight"
      },
      {
        "accessible": "false",
        "count": 3,
        "id": "233415",
        "title": "ALPINE RIDGE",
        "asset_type": "Campground",
        "attributes": [
          {
            "attribute_category": "site_details",
            "attribute_id": 65,
            "attribute_name": "Pets Allowed",
            "attribute_value": "Yes"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 10,
            "attribute_name": "Capacity/Size Rating",
            "attribute_value": "Single"
          },
          {
            "attribute_category": "site_details",
            "attribute_id": 0,
            "attribute_name": "Location Rating",
            "attribute_value": "Prime"
          }
        ],
        "rating": 4.6666665,
        "id_2": "32635",
        "campsite_reserve_type": "Site-Specific",
        "campsite_status": "Open",
        "city": "Amity",
        "country_code": "United States",
        "fee_templates_Off_Peak": "Off PeakSTANDARD ELECTRIC",
        "price": "PeakSTANDARD ELECTRIC",
        "price_2": "TransitionSTANDARD ELECTRIC",
        "fee_templates_Walk_In": "Walk InSTANDARD ELECTRIC",
        "latitude": "34.25997900000000",
        "longitude": "-93.23198400000000",
        "loop": "ALPINE RIDGE ",
        "title_2": "03",
        "notices": [
          {
            "text": "All sites Max Amps 50 - 20 feet to electricity.",
            "type": "warning"
          }
        ],
        "rating_2": 3,
        "id_3": "130",
        "org_name": "US Army Corps of Engineers",
        "id_4": "233415",
        "title_3": "ALPINE RIDGE",
        "parent_asset_type": "campground",
        "permitted_equipment": [
          {
            "equipment_name": "Tent",
            "max_length": 52
          },
          {
            "equipment_name": "RV",
            "max_length": 45
          },
          {
            "equipment_name": "Trailer",
            "max_length": 45
          }
        ],
        "url": "https://cdn.recreation.gov/public/2019/02/11/22/20/32635_954250c3-2d18-4127-8382-d789784dbea7_700.webp",
        "price_3": 24,
        "price_4": 24,
        "price_5": "night",
        "price_6": [
          {
            "end_date": "2020-09-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Peak Season",
            "season_type": "Peak",
            "start_date": "2020-05-01T00:00:00Z"
          },
          {
            "end_date": "2020-11-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2020-10-01T00:00:00Z"
          },
          {
            "end_date": "2021-04-30T00:00:00Z",
            "prices": [
              {
                "amount": 24,
                "attribute": "Off PeakSTANDARD ELECTRIC"
              }
            ],
            "rate_map": {
              "Off PeakSTANDARD ELECTRIC": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              },
              "Off PeakSTANDARD ELECTRICu18-00p0-00w0-00h0-00e0-00s0-00wh0-00d0-00pp0-00": {
                "group_fees": null,
                "single_amount_fees": {
                  "deposit": 0,
                  "holiday": 0,
                  "per_night": 24,
                  "per_person": 0,
                  "weekend": 0
                }
              }
            },
            "season_description": "Non-Peak Season",
            "season_type": "Off Peak",
            "start_date": "2021-03-01T00:00:00Z"
          }
        ],
        "reservable": true,
        "state_code": "Arkansas",
        "type": "STANDARD ELECTRIC",
        "type_of_use": "Overnight"
      }
    ],
    "ok": true
  },
  {
    "id": "e_7ddf41a294c9",
    "function": "search_e_7ddf41a294c9",
    "origin": "https://www.recreation.gov",
    "template": "/api/search/geo?exact={exact}&fq={fq}&q={q}&radius={radius}&size={size}&sort={sort}&start={start}",
    "semantics": "search",
    "response_format": "json",
    "arguments": [
      false,
      "-entity_type:(tour OR timedentry_tour)",
      "Alpine Ridge",
      165,
      200,
      "score",
      0
    ],
    "row_count": 158,
    "rows": [
      {
        "count": 1,
        "rating": 2.479768790261594,
        "rating_2": 4.4362745,
        "count_2": 1,
        "campsite_reserve_type": [
          "Site-Specific"
        ],
        "campsite_type_of_use": [
          "Overnight"
        ],
        "count_3": "48",
        "city": "Amity",
        "country_code": "United States",
        "description": "Alpine Ridge Campground sits on the banks of DeGray Lake in the foothills of the Quachita Mountains. The lake attracts visitors far and wide for fishing tournaments, triathlons, water sports and more.\nThe DeGray Lake Resort State Park offers golf cou",
        "distance": "0.00",
        "id": "233415",
        "entity_type": "campground",
        "date": "2018-09-30T00:00:00Z",
        "has_lottery": false,
        "id_2": "233415_asset",
        "latitude": "34.25861110000000",
        "longitude": "-93.22833330000000",
        "title": "ALPINE RIDGE",
        "count_4": 204,
        "id_3": "130",
        "org_name": "US Army Corps of Engineers",
        "id_4": "149",
        "parent_name": "Degray Lake",
        "url": "https://cdn.recreation.gov/public/2020/10/22/12/31/233415_73e8dcfa-d56b-4e75-b2f0-b6b383b6373a_700.webp",
        "price": 24,
        "price_2": 24,
        "price_3": "night",
        "reservable": true,
        "state_code": "Arkansas",
        "type": "STANDARD",
        "count_5": null,
        "count_6": null,
        "count_7": null,
        "id_5": null
      },
      {
        "count": null,
        "rating": null,
        "rating_2": null,
        "count_2": null,
        "campsite_reserve_type": null,
        "campsite_type_of_use": [
          "na"
        ],
        "count_3": null,
        "city": "Hot Springs",
        "country_code": "United States",
        "description": null,
        "distance": "32.37",
        "id": "1037",
        "entity_type": "recarea",
        "date": "2018-09-30T00:00:00Z",
        "has_lottery": false,
        "id_2": "1037_asset",
        "latitude": "34.51130000000000",
        "longitude": "-93.05320000000000",
        "title": "Ouachita National Forest",
        "count_4": null,
        "id_3": "131",
        "org_name": "USDA Forest Service",
        "id_4": null,
        "parent_name": null,
        "url": "https://cdn.recreation.gov/public/2018/08/28/18/22/1037_2920123d-8b4b-43ab-bfa1-d48775287708_700.webp",
        "price": null,
        "price_2": null,
        "price_3": null,
        "reservable": true,
        "state_code": "Arkansas",
        "type": "Rec Area",
        "count_5": "5",
        "count_6": null,
        "count_7": null,
        "id_5": null
      },
      {
        "count": null,
        "rating": null,
        "rating_2": null,
        "count_2": null,
        "campsite_reserve_type": null,
        "campsite_type_of_use": [
          "na"
        ],
        "count_3": null,
        "city": "Hot Springs",
        "country_code": "United States",
        "description": "Hot Springs National Park has a rich cultural past. The grand architecture of our historic bathhouses is equally matched by the natural curiosities that have been drawing people here for hundreds of years. Ancient thermal springs, mountain views, inc",
        "distance": "33.18",
        "id": "2760",
        "entity_type": "recarea",
        "date": "2018-09-30T00:00:00Z",
        "has_lottery": false,
        "id_2": "2760_asset",
        "latitude": "34.52414400000000",
        "longitude": "-93.06332900000000",
        "title": "Hot Springs National Park",
        "count_4": null,
        "id_3": "128",
        "org_name": "National Park Service",
        "id_4": null,
        "parent_name": null,
        "url": "https://cdn.recreation.gov/public/2020/10/05/17/17/2760_79566141-1b2c-4f31-aff5-8aea4ec297f2_1440.webp",
        "price": null,
        "price_2": null,
        "price_3": null,
        "reservable": true,
        "state_code": "Arkansas",
        "type": "Rec Area",
        "count_5": "1",
        "count_6": null,
        "count_7": null,
        "id_5": null
      }
    ],
    "ok": true
  }
]
```

## www.thumbtack.com

Task: Go to https://www.thumbtack.com/ and find electricians near 10203.

Hand check: **yes** — The newly eligible app.thumbtack.com GraphQL ProListResponse query returns the electricians from the actual 10203 search, including Unlimited Electrical Solutions Group inc., Pro Grid Electric and FIXSERVICE LLC. The exact call uses recorded search/session identifiers; it is an SDK-only replay proof for this captured task, not a claim those identifiers remain reusable indefinitely.

Collection: planner success=True, timeout=False, 9 attached targets, 29 action markers. Recorder diagnostic count: 7.

Newly eligible origins: https://app.thumbtack.com.

SDK signatures:
```python
search_e_33567e97db52(deprecate_spr: bool, ir_referrer: str, keyword_pk: int, search_bar_query_pk: int, user_query_pk: int, zip_code: int) -> list[Row_e_33567e97db52]
list_e_4ebf4d6090f7(input: dict) -> list[Row_e_4ebf4d6090f7]
other_e_7bfb4cf4a49a() -> list[Row_e_7bfb4cf4a49a]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = list_e_4ebf4d6090f7(input={'searchFormAnswers': [], 'keywordPk': '102906937284094959', 'zipCode': '10203', 'projectPk': None, 'supportedSections': ['PRO_GROUP', 'MARKET_AVERAGES', 'PRICE_HIDING_UPSELL', 'HEADER', 'ERROR', 'NO_MORE_PROS', 'CATEGORY_NOT_SUPPORTED', 'PROJECT_PRICING', 'GUARANTEE', 'PRO_CURATION', 'NEAR_MATCH_PROS', 'INVALID_ZIP_CODE', 'QUICK_CONNECT'], 'supportedIntroTypes': ['CONTACT', 'FULFILLMENT', 'CALL', 'AVAILABILITY', 'ESTIMATION', 'INSTANT_BOOK_UPSELL', 'CONNECT_TO_BOOK'], 'searchBarQueryPk': '594583553105223681', 'userQueryPk': '594583572254040065', 'isNearMePage': False, 'sourcePage': 'FILTER_VIEW', 'sourceEvent': 'INITIAL_LOAD', 'proListReferrer': 'HOME_PAGE_SEARCH', 'isFromImproveSpMismatch': False})
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.thumbtack.com/proof.json`):
```json
[
  {
    "endpoint": "e_4ebf4d6090f7",
    "request_seq": 219,
    "url": "https://app.thumbtack.com/graphql",
    "rows": [
      {
        "id": "594583573495144450",
        "multimodalQueryPk": null,
        "multimodalDiagnosisPk": null,
        "sprigSurveyGroup": "baseline",
        "proListType": "DEFAULT",
        "id_2": "594583573496807431",
        "id_3": "122769389996753250",
        "categoryMetaType": 1,
        "paginationCta": null,
        "isOpinionated": true,
        "isOpinionatedV2": true,
        "isInMvp": true,
        "viewTrackingData_eventType": "pro list/instant results view",
        "viewTrackingData_kvPairsJSON": "{\"categoryPK\":\"122769389996753250\",\"searchRequestPK\":\"594583573495144450\",\"numberOfServicesReturned\":4,\"initialPageLoad\":true,\"services\":[{\"rank\":1,\"servicePK\":\"488555431776854021\",\"hasReview\":true,\"rating\":4.651162790697675,\"isOnline\":false,\"isTopPro\":false,\"isInstantBook\":false},{\"rank\":2,\"servicePK\":\"580085482680041480\",\"hasReview\":true,\"rating\":4.777777777777778,\"isOnline\":false,\"costEstimate\":17500,\"costEstimateUnit\":\"service call\",\"isTopPro\":true,\"isInstantBook\":false},{\"rank\":3,\"servicePK\":\"421506539415126040\",\"hasReview\":true,\"rating\":4.881057268722467,\"isOnline\":false,\"costEstimate\":0,\"costEstimateUnit\":\"service call\",\"isTopPro\":true,\"isInstantBook\":false},{\"rank\":4,\"servicePK\":\"572451997823107073\",\"hasReview\":true,\"rating\":5,\"isOnline\":false,\"isTopPro\":true,\"isInstantBook\":false}],\"keywordPK\":\"102906937284094959\",\"success\":true,\"sourcePage\":\"filter_view\",\"sourceEvent\":\"initial_load\",\"userQueryPk\":\"594583572254040065\",\"isInOSLExpansion\":true,\"isUpfrontMultiConnect\":false}",
        "viewTrackingData___typename": "TrackingData",
        "viewTrackingDataV2_clientEventsV1Base64": "kgLdAQoCCAESOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgwAkiBwPCrvdOYoAhYgcCBgfbSmKAIGAEgATAEShcIhcCWobrS7OMGEAEYASVT1pRAKABIAEopCIiAhfTElbiGCBACGAEljuOYQCgAONyIAUIMc2VydmljZSBjYWxsSAFKJwiYgN+C7r7f7AUQAxgBJZ8xnEAoADgAQgxzZXJ2aWNlIGNhbGxIAUoXCIGA1unxwfD4BxAEGAElAACgQCgASAFSDAiCwNf7wdOYoAgQAVgA",
        "viewTrackingDataV2___typename": "TrackingDataV2",
        "priceHidingUpsellStickyFooter": null,
        "isInMcplGuidanceExperiment": false,
        "sections": [
          {
            "clientId": "-proList-sections-clientId-headerSection",
            "pageNumber": 1,
            "titleV3": {
              "segments": [
                {
                  "text": "Matching electricians",
                  "url": null,
                  "color": null,
                  "colorV2": null,
                  "emphasis": [
                    "BOLD"
                  ],
                  "clickAction": null,
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "__typename": "FormattedTextSegment"
                }
              ],
              "__typename": "FormattedText"
            },
            "backgroundColor": null,
            "subtitle": "Our criteria",
            "projectDetailsCta": null,
            "theme": "LARGE_TITLE",
            "toolTip": {
              "icon": "INFO",
              "clickTrackingData": {
                "eventType": "pro list/header section icon click",
                "kvPairsJSON": "{\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"isSecondaryHeader\":false}",
                "__typename": "TrackingData"
              },
              "toolTipText": {
                "segments": [
                  {
                    "text": "Our pros match your search, have reviews from real customers, and pay for visibility on our site.",
                    "emphasis": [],
                    "url": null,
                    "clickTrackingData": null,
                    "clickTrackingDataV2": null,
                    "__typename": "FormattedTextSegment"
                  },
                  {
                    "text": "\n",
                    "emphasis": [],
                    "url": null,
                    "clickTrackingData": null,
                    "clickTrackingDataV2": null,
                    "__typename": "FormattedTextSegment"
                  },
                  {
                    "text": "Learn more",
                    "emphasis": [
                      "UNDERLINE"
                    ],
                    "url": "https://help.thumbtack.com/article/how-to-find-a-pro-on-thumbtack-1",
                    "clickTrackingData": {
                      "eventType": "pro list/header section tool tip click",
                      "kvPairsJSON": "{\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"isSecondaryHeader\":false}",
                      "__typename": "TrackingData"
                    },
                    "clickTrackingDataV2": null,
                    "__typename": "FormattedTextSegment"
                  }
                ],
                "__typename": "FormattedText"
              },
              "__typename": "HeaderSectionToolTip"
            },
            "__typename": "HeaderSection"
          },
          {
            "proAvatars": [
              {
                "imageV2": {
                  "imagePk": "593901107475996681",
                  "__typename": "Image"
                },
                "initials": "S",
                "fullName": "Super Services",
                "__typename": "UserAvatar"
              },
              {
                "imageV2": {
                  "imagePk": "580085602421006340",
                  "__typename": "Image"
                },
                "initials": "U",
                "fullName": "Unlimited Electrical Solutions Group inc.",
                "__typename": "UserAvatar"
              },
              {
                "imageV2": {
                  "imagePk": "421506698724376602",
                  "__typename": "Image"
                },
                "initials": "P",
                "fullName": "Pro Grid Electric",
                "__typename": "UserAvatar"
              }
            ],
            "headline": {
              "segments": [
                {
                  "text": "Get quotes from your top 4 matches",
                  "emphasis": [
                    "BOLD"
                  ],
                  "url": null,
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "__typename": "FormattedTextSegment"
                }
              ],
              "__typename": "FormattedText"
            },
            "quickConnectDescription": {
              "segments": [
                {
                  "text": "These pros match your project, are highly-rated, and respond quickly.",
                  "emphasis": [],
                  "url": null,
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "__typename": "FormattedTextSegment"
                }
              ],
              "__typename": "FormattedText"
            },
            "quickConnectTokenCta": {
              "cta": {
                "text": "Get 4 quotes",
                "clickTrackingData": {
                  "eventType": "pro list/curation section cta click",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"isMCPL\":false,\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"curatedServicePks\":[\"488555431776854021\",\"580085482680041480\",\"421506539415126040\",\"572451997823107073\"],\"ctaText\":\"Get 4 quotes\",\"variant\":\"QUICK_CONNECT\"}",
                  "__typename": "TrackingData"
                },
                "clickTrackingDataV2": {
                  "clientEventsV1Base64": "uguLAQoCCAQSOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgwAkiBwPCrvdOYoAhYgcCBgfbSmKAIGgwIgsDX+8HTmKAIEAEgAjI4CAISJIXAlqG60uzjBoiAhfTElbiGCJiA34Luvt/sBYGA1unxwfD4BxoMR2V0IDQgcXVvdGVzIAA=",
                  "__typename": "TrackingDataV2"
                },
                "redirectUrl": null,
                "size": null,
                "theme": "PRIMARY_BUTTON",
                "themeV2": null,
                "leftIcon": null,
                "rightIcon": null,
                "__typename": "Cta"
              },
              "token": "{\"IntroType\":\"availability\",\"RequestCategoryPK\":122769389996753250,\"CtaText\":\"Get 4 quotes\"}",
              "__typename": "TokenCta"
            },
            "quickConnectSourceToken": "{\"RequestCategoryPK\":\"122769389996753250\",\"ServicePKs\":[488555431776854021,580085482680041480,421506539415126040,572451997823107073],\"SearchFormPK\":574708616684986382,\"SearchFormAnswers\":[{\"questionID\":\"462400980449918976\",\"textAnswers\":[\"10203\"]}],\"ProListRequestPK\":594583573495144450,\"ProjectPK\":594583573496807431,\"ZipCode\":\"10203\",\"PageSource\":\"filter_view_quick_connect\",\"IrReferrer\":\"HOME_PAGE_SEARCH\",\"IsNearMePage\":false,\"UserQueryPK\":594583572254040065,\"IsInHideProPricingForChx\":true}",
            "viewTrackingData": {
              "eventType": "pro list/curation section view",
              "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"isMCPL\":false,\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"curatedServicePks\":[\"488555431776854021\",\"580085482680041480\",\"421506539415126040\",\"572451997823107073\"],\"variant\":\"QUICK_CONNECT\"}",
              "__typename": "TrackingData"
            },
            "viewTrackingDataV2": {
              "clientEventsV1Base64": "ugt9CgIIARI7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAgaDAiCwNf7wdOYoAgQASACMioIAhIkhcCWobrS7OMGiICF9MSVuIYImIDfgu6+3+wFgYDW6fHB8PgHIAA=",
              "__typename": "TrackingDataV2"
            },
            "__typename": "ProListQuickConnectSection",
            "clientId": "-proList-sections-clientId-quickConnectSection",
            "pageNumber": 1
          },
          {
            "pageNumber": 1,
            "backgroundColor": null,
            "title": null,
            "proListResults": [
              {
                "clientId": "-proList-sections-proListResults-clientId-488555431776854021",
                "url": "/ny/new-york/central-air-conditioning-repair/super-services/service/488555431776854021?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=488555431776854021&zipCode=10203&zip_code=10203",
                "cta": {
                  "text": "View profile",
                  "clickTrackingData": {
                    "eventType": "pro list/pro card click",
                    "kvPairsJSON": "{\"servicePK\":\"488555431776854021\",\"rank\":1,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                    "__typename": "TrackingData"
                  },
                  "clickTrackingDataV2": null,
                  "redirectUrl": "/ny/new-york/central-air-conditioning-repair/super-services/service/488555431776854021?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=488555431776854021&zipCode=10203&zip_code=10203",
                  "size": null,
                  "theme": "PRIMARY_BUTTON",
                  "themeV2": null,
                  "leftIcon": null,
                  "rightIcon": null,
                  "__typename": "Cta"
                },
                "viewTrackingData": {
                  "eventType": "pro list/pro card view",
                  "kvPairsJSON": "{\"servicePK\":\"488555431776854021\",\"searchRequestPK\":\"594583573495144450\",\"categoryPK\":\"122769389996753250\",\"keywordPK\":\"102906937284094959\",\"zipCode\":\"10203\",\"urgencySignalStrings\":[\"LICENSED\"],\"isInstantBookable\":false,\"isExpandedSupply\":false,\"avgReviewRating\":4.651162790697675,\"businessFactsSignalStrings\":[\"85 hires on Thumbtack\",\"Serves New York, NY\",\"Responds in about 3 min\"],\"isTopPro\":false,\"numReviews\":43,\"isInOSLExpansion\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "ugLIAQoCCAESOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgohcCWobrS7OMGMAJIgcDwq73TmKAIIAEqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIITElDRU5TRUQ6FTg1IGhpcmVzIG9uIFRodW1idGFjazoTU2VydmVzIE5ldyBZb3JrLCBOWToXUmVzcG9uZHMgaW4gYWJvdXQgMyBtaW5IAFVT1pRAWCtyDAiCwNf7wdOYoAgQAXgAgAEA",
                  "__typename": "TrackingDataV2"
                },
                "businessFacts": [
                  {
                    "icon": "TROPHY",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "85 hires on Thumbtack",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "MAP_PIN",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Serves New York, NY",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "CHAT",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Responds in about ",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        },
                        {
                          "text": "3 min",
                          "emphasis": [
                            "BOLD"
                          ],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  }
                ],
                "businessSummaryPrefab": {
                  "businessSummary": {
                    "avatar": {
                      "imagePk": "593901107475996681",
                      "__typename": "Image"
                    },
                    "avatarAltText": "Super Services",
                    "avatarClickTrackingData": null,
                    "avatarURL": "https://production-next-images-cdn.thumbtack.com/i/593901107475996681/desktop/standard/400square-legacy",
                    "badge": null,
                    "proAvatar": {
                      "imageV2": {
                        "imagePk": "593901107475996681",
                        "__typename": "Image"
                      },
                      "initials": "S",
                      "fullName": "Super Services",
                      "__typename": "UserAvatar"
                    },
                    "badges": [],
                    "isOnline": false,
                    "businessName": "Super Services",
                    "icon": null,
                    "reviewSummaryPrefab": {
                      "reviewSummary": {
                        "averageRating": {
                          "rating": 4.7,
                          "__typename": "StarRating"
                        },
                        "numReviews": 43,
                        "reviewQualifier": "Great",
                        "longNumReviewsFormattedText": {
                          "segments": [
                            {
                              "text": "43 reviews",
                              "emphasis": [],
                              "url": null,
                              "color": null,
                              "colorV2": null,
                              "clickTrackingData": null,
                              "clickTrackingDataV2": null,
                              "__typename": "FormattedTextSegment"
                            }
                          ],
                          "__typename": "FormattedText"
                        },
                        "__typename": "ReviewSummary"
                      },
                      "__typename": "ReviewSummaryPrefab"
                    },
                    "trackingDataReviewRatingClick": null,
                    "__typename": "BusinessSummary"
                  },
                  "__typename": "BusinessSummaryPrefab"
                },
                "clickTrackingData": {
                  "eventType": "pro list/pro card click",
                  "kvPairsJSON": "{\"servicePK\":\"488555431776854021\",\"rank\":1,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":false,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "clickTrackingDataV2": {
                  "clientEventsV1Base64": "ugLIAQoCCAQSOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgohcCWobrS7OMGMAJIgcDwq73TmKAIIAEqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIITElDRU5TRUQ6FTg1IGhpcmVzIG9uIFRodW1idGFjazoTU2VydmVzIE5ldyBZb3JrLCBOWToXUmVzcG9uZHMgaW4gYWJvdXQgMyBtaW5IAFVT1pRAWCtyDAiCwNf7wdOYoAgQAXgAgAEA",
                  "__typename": "TrackingDataV2"
                },
                "highlightedReview": null,
                "instantBookData": null,
                "priceInfo": {
                  "icon": null,
                  "priceV2": null,
                  "subTextV2": null,
                  "subTextPosition": "BOTTOM",
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "contactForPriceCta": null,
                  "__typename": "ProListPriceInfo"
                },
                "requestFlowCta": null,
                "relevantServiceCategories": null,
                "relevantServiceCategoryPks": [],
                "alternativeCategoryText": null,
                "servicePk": "488555431776854021",
                "categoryPk": "122769389996753250",
                "reviewPk": "499136804472995850",
                "urgencySignalPills": [
                  {
                    "icon": {
                      "type": "SECURITY",
                      "__typename": "Icon"
                    },
                    "tooltipText": "This pro has verified their business license with Thumbtack.",
                    "theme": "PURPLE",
                    "text": "Licensed",
                    "__typename": "ProProfileBasicInlinePill"
                  }
                ],
                "reviewFallback": {
                  "isReview": true,
                  "text": "Fan H. says, \"I highly recommend Super Services for all of your AC needs. I recently had an AC repaired and an AC replaced, and they did an excellent job. They were professional, efficient, and affordable. \n\nThey responded to my inquiries quickly. They answered my questions in details. They also provided me with a competitive estimate.\n\nI am very happy with the new AC unit that Super Services installed. It is working great. I would definitely recommend Super Services to anyone looking for an AC contractor.\"",
                  "__typename": "ProListReviewFallback"
                },
                "reviewSeeMoreClickTrackingData": {
                  "eventType": "pro list/review snippet click",
                  "kvPairsJSON": "{\"servicePK\":\"488555431776854021\",\"categoryPK\":\"122769389996753250\",\"reviewPK\":\"499136804472995850\",\"searchRequestPK\":\"594583573495144450\",\"keywordPK\":\"102906937284094959\"}",
                  "__typename": "TrackingData"
                },
                "opinionatedSignal": null,
                "servicePageInputToken": "{\"Input\":{\"supportedSections\":null},\"ServicePK\":488555431776854021,\"CategoryPK\":122769389996753250,\"SupportedCategoryPKs\":null,\"ProjectPK\":594583573496807431,\"KeywordPK\":102906937284094959,\"RequestPK\":null,\"ProListRequestPK\":594583573495144450,\"SearchQuery\":\"electricians\",\"ZipCode\":\"10203\",\"Source\":\"filter_view\",\"SearchFormID\":574708616684986382,\"SearchFormAnswers\":[{\"questionID\":\"462400980449918976\",\"textAnswers\":[\"10203\"]}],\"IsInNBWOnSPTreatment\":false,\"IsNearMePage\":false,\"proListServices\":[{\"servicePK\":\"488555431776854021\",\"numHires\":85,\"curatedProIndex\":0,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[],\"displayText\":\"\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false}},{\"servicePK\":\"580085482680041480\",\"numHires\":40,\"curatedProIndex\":1,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false,\"waivedValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"}}},{\"servicePK\":\"421506539415126040\",\"numHires\":354,\"curatedProIndex\":2,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"0\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":0,\"maxValue\":0,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$0/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount [truncated]",
                "experienceSignals": null,
                "__typename": "ProListResult"
              },
              {
                "clientId": "-proList-sections-proListResults-clientId-580085482680041480",
                "url": "/ny/east-elmhurst/electrical-repairs/unlimited-electrical-solutions-group-inc/service/580085482680041480?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=580085482680041480&zipCode=10203&zip_code=10203",
                "cta": {
                  "text": "View profile",
                  "clickTrackingData": {
                    "eventType": "pro list/pro card click",
                    "kvPairsJSON": "{\"servicePK\":\"580085482680041480\",\"rank\":2,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                    "__typename": "TrackingData"
                  },
                  "clickTrackingDataV2": null,
                  "redirectUrl": "/ny/east-elmhurst/electrical-repairs/unlimited-electrical-solutions-group-inc/service/580085482680041480?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=580085482680041480&zipCode=10203&zip_code=10203",
                  "size": null,
                  "theme": "PRIMARY_BUTTON",
                  "themeV2": null,
                  "leftIcon": null,
                  "rightIcon": null,
                  "__typename": "Cta"
                },
                "viewTrackingData": {
                  "eventType": "pro list/pro card view",
                  "kvPairsJSON": "{\"servicePK\":\"580085482680041480\",\"searchRequestPK\":\"594583573495144450\",\"categoryPK\":\"122769389996753250\",\"keywordPK\":\"102906937284094959\",\"zipCode\":\"10203\",\"urgencySignalStrings\":[\"OVERSERVED\"],\"isInstantBookable\":false,\"isExpandedSupply\":false,\"avgReviewRating\":4.777777777777778,\"businessFactsSignalStrings\":[\"40 hires on Thumbtack\",\"Serves New York, NY\",\"Responds in about 1 hour\"],\"highlightedReview\":\"Joseph A. says, \\\"Georgie is amazing Found my electrician for life!!\\\"\",\"isTopPro\":true,\"numReviews\":36,\"isInOSLExpansion\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "ugKRAgoCCAESOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgoiICF9MSVuIYIMAJIgcDwq73TmKAIIAIqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIKT1ZFUlNFUlZFRDoVNDAgaGlyZXMgb24gVGh1bWJ0YWNrOhNTZXJ2ZXMgTmV3IFlvcmssIE5ZOhhSZXNwb25kcyBpbiBhYm91dCAxIGhvdXJCREpvc2VwaCBBLiBzYXlzLCAiR2VvcmdpZSBpcyBhbWF6aW5nIEZvdW5kIG15IGVsZWN0cmljaWFuIGZvciBsaWZlISEiSAFVjuOYQFgkcgwIgsDX+8HTmKAIEAF4AIABAA==",
                  "__typename": "TrackingDataV2"
                },
                "businessFacts": [
                  {
                    "icon": "TROPHY",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "40 hires on Thumbtack",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "MAP_PIN",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Serves New York, NY",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "CHAT",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Responds in about ",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        },
                        {
                          "text": "1 hour",
                          "emphasis": [
                            "BOLD"
                          ],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  }
                ],
                "businessSummaryPrefab": {
                  "businessSummary": {
                    "avatar": {
                      "imagePk": "580085602421006340",
                      "__typename": "Image"
                    },
                    "avatarAltText": "Unlimited Electrical Solutions Group inc.",
                    "avatarClickTrackingData": null,
                    "avatarURL": "https://production-next-images-cdn.thumbtack.com/i/580085602421006340/desktop/standard/400square-legacy",
                    "badge": {
                      "icon": "topPro",
                      "text": "Top Pro",
                      "__typename": "BusinessSummaryBadge"
                    },
                    "proAvatar": {
                      "imageV2": {
                        "imagePk": "580085602421006340",
                        "__typename": "Image"
                      },
                      "initials": "U",
                      "fullName": "Unlimited Electrical Solutions Group inc.",
                      "__typename": "UserAvatar"
                    },
                    "badges": [],
                    "isOnline": false,
                    "businessName": "Unlimited Electrical Solutions Group inc.",
                    "icon": null,
                    "reviewSummaryPrefab": {
                      "reviewSummary": {
                        "averageRating": {
                          "rating": 4.8,
                          "__typename": "StarRating"
                        },
                        "numReviews": 36,
                        "reviewQualifier": "Great",
                        "longNumReviewsFormattedText": {
                          "segments": [
                            {
                              "text": "36 reviews",
                              "emphasis": [],
                              "url": null,
                              "color": null,
                              "colorV2": null,
                              "clickTrackingData": null,
                              "clickTrackingDataV2": null,
                              "__typename": "FormattedTextSegment"
                            }
                          ],
                          "__typename": "FormattedText"
                        },
                        "__typename": "ReviewSummary"
                      },
                      "__typename": "ReviewSummaryPrefab"
                    },
                    "trackingDataReviewRatingClick": null,
                    "__typename": "BusinessSummary"
                  },
                  "__typename": "BusinessSummaryPrefab"
                },
                "clickTrackingData": {
                  "eventType": "pro list/pro card click",
                  "kvPairsJSON": "{\"servicePK\":\"580085482680041480\",\"rank\":2,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":false,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "clickTrackingDataV2": {
                  "clientEventsV1Base64": "ugKRAgoCCAQSOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgoiICF9MSVuIYIMAJIgcDwq73TmKAIIAIqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIKT1ZFUlNFUlZFRDoVNDAgaGlyZXMgb24gVGh1bWJ0YWNrOhNTZXJ2ZXMgTmV3IFlvcmssIE5ZOhhSZXNwb25kcyBpbiBhYm91dCAxIGhvdXJCREpvc2VwaCBBLiBzYXlzLCAiR2VvcmdpZSBpcyBhbWF6aW5nIEZvdW5kIG15IGVsZWN0cmljaWFuIGZvciBsaWZlISEiSAFVjuOYQFgkcgwIgsDX+8HTmKAIEAF4AIABAA==",
                  "__typename": "TrackingDataV2"
                },
                "highlightedReview": {
                  "segments": [
                    {
                      "text": "Joseph A. says, \"",
                      "emphasis": [],
                      "url": null,
                      "color": "BLACK300",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    },
                    {
                      "text": "Georgie is amazing Found my ",
                      "emphasis": [],
                      "url": null,
                      "color": "BLACK300",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    },
                    {
                      "text": "electrician",
                      "emphasis": [
                        "BOLD"
                      ],
                      "url": null,
                      "color": "BLACK",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    }
                  ],
                  "__typename": "FormattedText"
                },
                "instantBookData": null,
                "priceInfo": {
                  "icon": null,
                  "priceV2": null,
                  "subTextV2": null,
                  "subTextPosition": "BOTTOM",
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "contactForPriceCta": null,
                  "__typename": "ProListPriceInfo"
                },
                "requestFlowCta": null,
                "relevantServiceCategories": null,
                "relevantServiceCategoryPks": [],
                "alternativeCategoryText": null,
                "servicePk": "580085482680041480",
                "categoryPk": "122769389996753250",
                "reviewPk": "580089300578582531",
                "urgencySignalPills": [
                  {
                    "icon": {
                      "type": "DATE_PLACEHOLDER",
                      "__typename": "Icon"
                    },
                    "tooltipText": null,
                    "theme": "YELLOW",
                    "text": "Limited Availability",
                    "__typename": "ProProfileBasicInlinePill"
                  }
                ],
                "reviewFallback": {
                  "isReview": true,
                  "text": "Joseph A. says, \"Georgie is amazing Found my electrician for life!!\"",
                  "__typename": "ProListReviewFallback"
                },
                "reviewSeeMoreClickTrackingData": {
                  "eventType": "pro list/review snippet click",
                  "kvPairsJSON": "{\"servicePK\":\"580085482680041480\",\"categoryPK\":\"122769389996753250\",\"reviewPK\":\"580089300578582531\",\"searchRequestPK\":\"594583573495144450\",\"keywordPK\":\"102906937284094959\"}",
                  "__typename": "TrackingData"
                },
                "opinionatedSignal": null,
                "servicePageInputToken": "{\"Input\":{\"supportedSections\":null},\"ServicePK\":580085482680041480,\"CategoryPK\":122769389996753250,\"SupportedCategoryPKs\":null,\"ProjectPK\":594583573496807431,\"KeywordPK\":102906937284094959,\"RequestPK\":null,\"ProListRequestPK\":594583573495144450,\"SearchQuery\":\"electricians\",\"ZipCode\":\"10203\",\"Source\":\"filter_view\",\"SearchFormID\":574708616684986382,\"SearchFormAnswers\":[{\"questionID\":\"462400980449918976\",\"textAnswers\":[\"10203\"]}],\"IsInNBWOnSPTreatment\":false,\"IsNearMePage\":false,\"proListServices\":[{\"servicePK\":\"488555431776854021\",\"numHires\":85,\"curatedProIndex\":0,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[],\"displayText\":\"\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false}},{\"servicePK\":\"580085482680041480\",\"numHires\":40,\"curatedProIndex\":1,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false,\"waivedValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"}}},{\"servicePK\":\"421506539415126040\",\"numHires\":354,\"curatedProIndex\":2,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"0\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":0,\"maxValue\":0,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$0/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount [truncated]",
                "experienceSignals": null,
                "__typename": "ProListResult"
              },
              {
                "clientId": "-proList-sections-proListResults-clientId-421506539415126040",
                "url": "/ny/elmhurst/electrical-repairs/pro-grid-electric/service/421506539415126040?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=421506539415126040&zipCode=10203&zip_code=10203",
                "cta": {
                  "text": "View profile",
                  "clickTrackingData": {
                    "eventType": "pro list/pro card click",
                    "kvPairsJSON": "{\"servicePK\":\"421506539415126040\",\"rank\":3,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                    "__typename": "TrackingData"
                  },
                  "clickTrackingDataV2": null,
                  "redirectUrl": "/ny/elmhurst/electrical-repairs/pro-grid-electric/service/421506539415126040?category_pk=122769389996753250&ir_referrer=HOME_PAGE_SEARCH&is_near_me_page=false&keyword_pk=102906937284094959&lp_request_pk=594583573495144450&project_pk=594583573496807431&service_pk=421506539415126040&zipCode=10203&zip_code=10203",
                  "size": null,
                  "theme": "PRIMARY_BUTTON",
                  "themeV2": null,
                  "leftIcon": null,
                  "rightIcon": null,
                  "__typename": "Cta"
                },
                "viewTrackingData": {
                  "eventType": "pro list/pro card view",
                  "kvPairsJSON": "{\"servicePK\":\"421506539415126040\",\"searchRequestPK\":\"594583573495144450\",\"categoryPK\":\"122769389996753250\",\"keywordPK\":\"102906937284094959\",\"zipCode\":\"10203\",\"urgencySignalStrings\":[\"OVERSERVED\"],\"isInstantBookable\":false,\"isExpandedSupply\":false,\"avgReviewRating\":4.881057268722467,\"businessFactsSignalStrings\":[\"354 hires on Thumbtack\",\"Serves New York, NY\",\"Responds within a day\"],\"highlightedReview\":\"Antony R. says, \\\"Was very knowledgeable and was able to explain everything to me in a understandable way... Very professional work... Will definitely be calling back for more projects and recommending to all my friends and family... He did such an amazing job!\\\"\",\"isTopPro\":true,\"numReviews\":227,\"isInOSLExpansion\":true,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "ugLSAwoCCAESOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgomIDfgu6+3+wFMAJIgcDwq73TmKAIIAMqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIKT1ZFUlNFUlZFRDoWMzU0IGhpcmVzIG9uIFRodW1idGFjazoTU2VydmVzIE5ldyBZb3JrLCBOWToVUmVzcG9uZHMgd2l0aGluIGEgZGF5QoUCQW50b255IFIuIHNheXMsICJXYXMgdmVyeSBrbm93bGVkZ2VhYmxlIGFuZCB3YXMgYWJsZSB0byBleHBsYWluIGV2ZXJ5dGhpbmcgdG8gbWUgaW4gYSB1bmRlcnN0YW5kYWJsZSB3YXkuLi4gVmVyeSBwcm9mZXNzaW9uYWwgd29yay4uLiBXaWxsIGRlZmluaXRlbHkgYmUgY2FsbGluZyBiYWNrIGZvciBtb3JlIHByb2plY3RzIGFuZCByZWNvbW1lbmRpbmcgdG8gYWxsIG15IGZyaWVuZHMgYW5kIGZhbWlseS4uLiBIZSBkaWQgc3VjaCBhbiBhbWF6aW5nIGpvYiEiSAFVnzGcQFjjAXIMCILA1/vB05igCBABeACAAQA=",
                  "__typename": "TrackingDataV2"
                },
                "businessFacts": [
                  {
                    "icon": "TROPHY",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "354 hires on Thumbtack",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "MAP_PIN",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Serves New York, NY",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  },
                  {
                    "icon": "CHAT",
                    "formattedText": {
                      "segments": [
                        {
                          "text": "Responds within ",
                          "emphasis": [],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        },
                        {
                          "text": "a day",
                          "emphasis": [
                            "BOLD"
                          ],
                          "url": null,
                          "color": null,
                          "colorV2": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "__typename": "ProListBusinessFact"
                  }
                ],
                "businessSummaryPrefab": {
                  "businessSummary": {
                    "avatar": {
                      "imagePk": "421506698724376602",
                      "__typename": "Image"
                    },
                    "avatarAltText": "Pro Grid Electric",
                    "avatarClickTrackingData": null,
                    "avatarURL": "https://production-next-images-cdn.thumbtack.com/i/421506698724376602/desktop/standard/400square-legacy",
                    "badge": {
                      "icon": "topPro",
                      "text": "Top Pro",
                      "__typename": "BusinessSummaryBadge"
                    },
                    "proAvatar": {
                      "imageV2": {
                        "imagePk": "421506698724376602",
                        "__typename": "Image"
                      },
                      "initials": "P",
                      "fullName": "Pro Grid Electric",
                      "__typename": "UserAvatar"
                    },
                    "badges": [],
                    "isOnline": false,
                    "businessName": "Pro Grid Electric",
                    "icon": null,
                    "reviewSummaryPrefab": {
                      "reviewSummary": {
                        "averageRating": {
                          "rating": 4.9,
                          "__typename": "StarRating"
                        },
                        "numReviews": 227,
                        "reviewQualifier": "Excellent",
                        "longNumReviewsFormattedText": {
                          "segments": [
                            {
                              "text": "227 reviews",
                              "emphasis": [],
                              "url": null,
                              "color": null,
                              "colorV2": null,
                              "clickTrackingData": null,
                              "clickTrackingDataV2": null,
                              "__typename": "FormattedTextSegment"
                            }
                          ],
                          "__typename": "FormattedText"
                        },
                        "__typename": "ReviewSummary"
                      },
                      "__typename": "ReviewSummaryPrefab"
                    },
                    "trackingDataReviewRatingClick": null,
                    "__typename": "BusinessSummary"
                  },
                  "__typename": "BusinessSummaryPrefab"
                },
                "clickTrackingData": {
                  "eventType": "pro list/pro card click",
                  "kvPairsJSON": "{\"servicePK\":\"421506539415126040\",\"rank\":3,\"categoryPK\":\"122769389996753250\",\"zipCode\":\"10203\",\"searchRequestPK\":\"594583573495144450\",\"clickOrigin\":\"filter_view-initial_load\",\"keywordPK\":\"102906937284094959\",\"isExpandedSupply\":false,\"isCta\":false,\"isCuratedCarouselPro\":false,\"isNearMatchCarouselPro\":false,\"isPlToRfQuickConnect\":false}",
                  "__typename": "TrackingData"
                },
                "clickTrackingDataV2": {
                  "clientEventsV1Base64": "ugLSAwoCCAQSOwoFMTAyMDMQ4oKxwMHDitoBGO/X942Hqua2ASCHgL38wdOYoAgomIDfgu6+3+wFMAJIgcDwq73TmKAIIAMqGGZpbHRlcl92aWV3LWluaXRpYWxfbG9hZDIKT1ZFUlNFUlZFRDoWMzU0IGhpcmVzIG9uIFRodW1idGFjazoTU2VydmVzIE5ldyBZb3JrLCBOWToVUmVzcG9uZHMgd2l0aGluIGEgZGF5QoUCQW50b255IFIuIHNheXMsICJXYXMgdmVyeSBrbm93bGVkZ2VhYmxlIGFuZCB3YXMgYWJsZSB0byBleHBsYWluIGV2ZXJ5dGhpbmcgdG8gbWUgaW4gYSB1bmRlcnN0YW5kYWJsZSB3YXkuLi4gVmVyeSBwcm9mZXNzaW9uYWwgd29yay4uLiBXaWxsIGRlZmluaXRlbHkgYmUgY2FsbGluZyBiYWNrIGZvciBtb3JlIHByb2plY3RzIGFuZCByZWNvbW1lbmRpbmcgdG8gYWxsIG15IGZyaWVuZHMgYW5kIGZhbWlseS4uLiBIZSBkaWQgc3VjaCBhbiBhbWF6aW5nIGpvYiEiSAFVnzGcQFjjAXIMCILA1/vB05igCBABeACAAQA=",
                  "__typename": "TrackingDataV2"
                },
                "highlightedReview": {
                  "segments": [
                    {
                      "text": "Antony R. says, \"",
                      "emphasis": [],
                      "url": null,
                      "color": "BLACK300",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    },
                    {
                      "text": "Was very ",
                      "emphasis": [],
                      "url": null,
                      "color": "BLACK300",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    },
                    {
                      "text": "knowledgeable",
                      "emphasis": [
                        "BOLD"
                      ],
                      "url": null,
                      "color": "BLACK",
                      "colorV2": null,
                      "clickTrackingData": null,
                      "clickTrackingDataV2": null,
                      "__typename": "FormattedTextSegment"
                    }
                  ],
                  "__typename": "FormattedText"
                },
                "instantBookData": null,
                "priceInfo": {
                  "icon": null,
                  "priceV2": null,
                  "subTextV2": null,
                  "subTextPosition": "BOTTOM",
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "contactForPriceCta": null,
                  "__typename": "ProListPriceInfo"
                },
                "requestFlowCta": null,
                "relevantServiceCategories": null,
                "relevantServiceCategoryPks": [],
                "alternativeCategoryText": null,
                "servicePk": "421506539415126040",
                "categoryPk": "122769389996753250",
                "reviewPk": "424729328951484444",
                "urgencySignalPills": [
                  {
                    "icon": {
                      "type": "DATE_PLACEHOLDER",
                      "__typename": "Icon"
                    },
                    "tooltipText": null,
                    "theme": "YELLOW",
                    "text": "Limited Availability",
                    "__typename": "ProProfileBasicInlinePill"
                  }
                ],
                "reviewFallback": {
                  "isReview": true,
                  "text": "Antony R. says, \"Was very knowledgeable and was able to explain everything to me in a understandable way... Very professional work... Will definitely be calling back for more projects and recommending to all my friends and family... He did such an amazing job!\"",
                  "__typename": "ProListReviewFallback"
                },
                "reviewSeeMoreClickTrackingData": {
                  "eventType": "pro list/review snippet click",
                  "kvPairsJSON": "{\"servicePK\":\"421506539415126040\",\"categoryPK\":\"122769389996753250\",\"reviewPK\":\"424729328951484444\",\"searchRequestPK\":\"594583573495144450\",\"keywordPK\":\"102906937284094959\"}",
                  "__typename": "TrackingData"
                },
                "opinionatedSignal": null,
                "servicePageInputToken": "{\"Input\":{\"supportedSections\":null},\"ServicePK\":421506539415126040,\"CategoryPK\":122769389996753250,\"SupportedCategoryPKs\":null,\"ProjectPK\":594583573496807431,\"KeywordPK\":102906937284094959,\"RequestPK\":null,\"ProListRequestPK\":594583573495144450,\"SearchQuery\":\"electricians\",\"ZipCode\":\"10203\",\"Source\":\"filter_view\",\"SearchFormID\":574708616684986382,\"SearchFormAnswers\":[{\"questionID\":\"462400980449918976\",\"textAnswers\":[\"10203\"]}],\"IsInNBWOnSPTreatment\":false,\"IsNearMePage\":false,\"proListServices\":[{\"servicePK\":\"488555431776854021\",\"numHires\":85,\"curatedProIndex\":0,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[],\"displayText\":\"\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false}},{\"servicePK\":\"580085482680041480\",\"numHires\":40,\"curatedProIndex\":1,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount\":false,\"waivedValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"175\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":17500,\"maxValue\":17500,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$175/Service call\"}}},{\"servicePK\":\"421506539415126040\",\"numHires\":354,\"curatedProIndex\":2,\"priceData\":{\"finalValueDisplay\":{\"viewModelTerms\":[{\"minValueDisplay\":\"0\",\"prefix\":\"$\",\"postfix\":\"/Service call\",\"minValue\":0,\"maxValue\":0,\"topUnit\":\"$\",\"bottomUnit\":\"Service call\"}],\"displayText\":\"$0/Service call\"},\"isEstimate\":false,\"requested\":true,\"isDiscount [truncated]",
                "experienceSignals": null,
                "__typename": "ProListResult"
              }
            ],
            "clientId": "-proList-sections-clientId-proGroupSection-572451997823107073",
            "isOpinionated": true,
            "isOpinionatedV2": true,
            "__typename": "ProGroupSection"
          }
        ],
        "id_4": "574708616684986382",
        "projectDetails_categorySelector": null,
        "projectDetails_headerDismissTrackingData_eventType": "pro list/project details header dismiss",
        "projectDetails_headerDismissTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"numFilters\":6,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_headerDismissTrackingData___typename": "TrackingData",
        "projectDetails_hideHeaderFilters": true,
        "projectDetails_questions": [
          {
            "tag": null,
            "skipCta": {
              "text": "Skip",
              "clickTrackingData": {
                "eventType": "pro list/project details filter skip",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70311\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"userQueryPk\":\"594583572254040065\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": null,
              "redirectUrl": null,
              "size": null,
              "theme": "LINK",
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": {
                "type": "CARET_RIGHT",
                "color": "BLUE",
                "colorV2": null,
                "backgroundColor": null,
                "accessibilityLabel": null,
                "__typename": "Icon"
              },
              "__typename": "Cta"
            },
            "headerViewTrackingData": {
              "eventType": "pro list/project details header view filter",
              "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70311\",\"visibleFilterIndex\":0,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\"}",
              "__typename": "TrackingData"
            },
            "isAdditionalQuestion": false,
            "question": {
              "id": "70311",
              "label": "What's your timeline?",
              "question": "What's your timeline?",
              "singleSelect": {
                "options": [
                  {
                    "id": "7033",
                    "label": "Urgent — need a pro right away",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "7032",
                    "label": "Ready to hire, but not in a hurry",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "7030",
                    "label": "Still researching",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option"
                  }
                ],
                "placeholder": "Select answer",
                "value": null,
                "viewTrackingData": {
                  "eventType": "pro list/project details question view",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"questionPk\":\"70311\",\"questionType\":\"radio\",\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "igJkCgIIARABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAAKKelBDIFcmFkaW9IAFAAWABqDAiCwNf7wdOYoAgQAQ==",
                  "__typename": "TrackingDataV2"
                },
                "changeTrackingData": {
                  "eventType": "pro list/project details filter change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70311\",\"visibleFilterIndex\":0,\"questionType\":\"radio\",\"isRequired\":false,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "changeTrackingDataV2": {
                  "clientEventsV1Base64": "igJkCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAAKKelBDIFcmFkaW9IAFAAWABqDAiCwNf7wdOYoAgQAQ==",
                  "__typename": "TrackingDataV2"
                },
                "__typename": "SingleSelect"
              },
              "validator": {
                "atLeast": 0,
                "atMost": 1,
                "minLength": null,
                "maxLength": null,
                "__typename": "SearchFormQuestionValidator"
              },
              "singleSelectType": "RADIO",
              "questionIndex": null,
              "__typename": "SearchFormSingleSelectQuestion"
            },
            "__typename": "ProListQuestion"
          },
          {
            "tag": null,
            "skipCta": {
              "text": "Skip",
              "clickTrackingData": {
                "eventType": "pro list/project details filter skip",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70111\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"userQueryPk\":\"594583572254040065\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": null,
              "redirectUrl": null,
              "size": null,
              "theme": "LINK",
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": {
                "type": "CARET_RIGHT",
                "color": "BLUE",
                "colorV2": null,
                "backgroundColor": null,
                "accessibilityLabel": null,
                "__typename": "Icon"
              },
              "__typename": "Cta"
            },
            "headerViewTrackingData": {
              "eventType": "pro list/project details header view filter",
              "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70111\",\"visibleFilterIndex\":0,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\"}",
              "__typename": "TrackingData"
            },
            "isAdditionalQuestion": null,
            "question": {
              "id": "70111",
              "label": "When do you want to start?",
              "question": "When do you want to start?",
              "singleSelect": {
                "options": [
                  {
                    "id": "7010",
                    "label": "Within 48 hours",
                    "__typename": "TextOption"
                  },
                  {
                    "id": "7011",
                    "label": "Within a week",
                    "__typename": "TextOption"
                  },
                  {
                    "id": "7015",
                    "label": "Flexible on timeline",
                    "__typename": "TextOption"
                  }
                ],
                "placeholder": "Select answer",
                "value": null,
                "changeTrackingData": {
                  "eventType": "pro list/project details filter change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"70111\",\"visibleFilterIndex\":0,\"questionType\":\"dynamic_radio\",\"isRequired\":false,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"urgencyQuestionType\":\"NBW_V1\",\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "__typename": "DynamicSingleSelect"
              },
              "singleSelectType": "RADIO",
              "questionIndex": null,
              "__typename": "SearchFormDynamicSingleSelectQuestion"
            },
            "__typename": "ProListQuestion"
          },
          {
            "tag": null,
            "skipCta": {
              "text": "Skip",
              "clickTrackingData": {
                "eventType": "pro list/project details filter skip",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"userQueryPk\":\"594583572254040065\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": null,
              "redirectUrl": null,
              "size": null,
              "theme": "LINK",
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": {
                "type": "CARET_RIGHT",
                "color": "BLUE",
                "colorV2": null,
                "backgroundColor": null,
                "accessibilityLabel": null,
                "__typename": "Icon"
              },
              "__typename": "Cta"
            },
            "headerViewTrackingData": {
              "eventType": "pro list/project details header view filter",
              "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"visibleFilterIndex\":1,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\"}",
              "__typename": "TrackingData"
            },
            "isAdditionalQuestion": null,
            "question": {
              "id": "519582815184748572",
              "question": "What kinds of fixtures need work?",
              "label": "Fixture type",
              "multiSelect": {
                "options": [
                  {
                    "id": "389251979141922816",
                    "label": "Outlets",
                    "__typename": "Option"
                  },
                  {
                    "id": "389251979242840076",
                    "label": "Wiring",
                    "__typename": "Option"
                  },
                  {
                    "id": "389251979351900172",
                    "label": "Lights",
                    "__typename": "Option"
                  }
                ],
                "placeholder": "Select answer(s)",
                "value": null,
                "changeTrackingData": {
                  "eventType": "pro list/project details filter change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"visibleFilterIndex\":1,\"questionType\":\"checkbox\",\"isRequired\":false,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":false,\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "overrideSelectOptionId": null,
                "__typename": "MultiSelect"
              },
              "validator": {
                "atLeast": 0,
                "atMost": 8,
                "minLength": null,
                "maxLength": null,
                "__typename": "SearchFormQuestionValidator"
              },
              "multiSelectType": "CHECKBOX",
              "questionIndex": 1,
              "__typename": "SearchFormMultiSelectQuestion"
            },
            "__typename": "ProListQuestion"
          }
        ],
        "projectDetails_sidebar_viewTrackingData_eventType": "pro list/project details view",
        "projectDetails_sidebar_viewTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"numFilters\":6,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_SIDEBAR\",\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_sidebar_viewTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_text": "Reset filters",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData_eventType": "pro list/project details reset cta click",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_SIDEBAR\",\"eventCategoryPk\":\"122769389996753250\",\"isInOSLExpansion\":true}",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_clickTrackingDataV2": null,
        "url": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_size": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_theme": "LINK",
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_themeV2": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_leftIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_cta_rightIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_cta___typename": "Cta",
        "description": [
          {
            "text": "Reset all filters?",
            "emphasis": [
              "BOLD"
            ],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_heading___typename": "FormattedText",
        "description_2": [
          {
            "text": "If you reset your filters, you’ll need to start over and select new ones.",
            "emphasis": [],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_subheading___typename": "FormattedText",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_text": "Reset filters",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_eventType": "search form/reset confirmation modal cta click",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"clickAction\":\"RESET\",\"ctaText\":\"Reset filters\",\"isInOSLExpansion\":true}",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2_clientEventsV1Base64": "ggJSCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCINUmVzZXQgZmlsdGVycw==",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_2": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_size": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_theme": "PRIMARY_BUTTON",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_themeV2": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_leftIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm_rightIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_confirm___typename": "Cta",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_text": "Never mind",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_eventType": "search form/reset confirmation modal cta click",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"clickAction\":\"DISMISS\",\"ctaText\":\"Never mind\",\"isInOSLExpansion\":true}",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2_clientEventsV1Base64": "ggJPCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCIKTmV2ZXIgbWluZA==",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_3": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_size": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_theme": "SECONDARY_BUTTON",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_themeV2": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_leftIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline_rightIcon": null,
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_decline___typename": "Cta",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData_eventType": "search form/reset confirmation modal view",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"isInOSLExpansion\":true}",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingDataV2_clientEventsV1Base64": "ggJBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg=",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_viewTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData_eventType": "search form/reset confirmation modal dismiss",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"isInOSLExpansion\":true}",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingData___typename": "TrackingData",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2_clientEventsV1Base64": "ggJBCgIIAho7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg=",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_sidebar_resetCtaWithConfirmation_confirmation___typename": "SearchFormConfirmation",
        "projectDetails_sidebar_resetCtaWithConfirmation___typename": "SearchFormConfirmationCta",
        "description_3": [
          {
            "text": "Electrical and Wiring Repair",
            "emphasis": [
              "BOLD"
            ],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "title": "FormattedText",
        "projectDetails_sidebar_subtitle": null,
        "title_2": null,
        "description_4": null,
        "projectDetails_sidebar_categorySelector": null,
        "projectDetails_sidebar_projectPricingModal": null,
        "projectDetails_sidebar___typename": "ProListSidebar",
        "projectDetails_modalCta": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta_text": "Reset filters",
        "projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData_eventType": "pro list/project details reset cta click",
        "projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_MODAL\",\"eventCategoryPk\":\"122769389996753250\",\"isInOSLExpansion\":true}",
        "projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingData___typename": "TrackingData",
        "projectDetails_modal_resetCtaWithConfirmation_cta_clickTrackingDataV2": null,
        "url_4": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta_size": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta_theme": "LINK",
        "projectDetails_modal_resetCtaWithConfirmation_cta_themeV2": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta_leftIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta_rightIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_cta___typename": "Cta",
        "description_5": [
          {
            "text": "Reset all filters?",
            "emphasis": [
              "BOLD"
            ],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_heading___typename": "FormattedText",
        "description_6": [
          {
            "text": "If you reset your filters, you’ll need to start over and select new ones.",
            "emphasis": [],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_subheading___typename": "FormattedText",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_text": "Reset filters",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_eventType": "search form/reset confirmation modal cta click",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"clickAction\":\"RESET\",\"ctaText\":\"Reset filters\",\"isInOSLExpansion\":true}",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingData___typename": "TrackingData",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2_clientEventsV1Base64": "ggJSCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCINUmVzZXQgZmlsdGVycw==",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_5": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_size": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_theme": "PRIMARY_BUTTON",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_themeV2": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_leftIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm_rightIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_confirm___typename": "Cta",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_text": "Never mind",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_eventType": "search form/reset confirmation modal cta click",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"clickAction\":\"DISMISS\",\"ctaText\":\"Never mind\",\"isInOSLExpansion\":true}",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingData___typename": "TrackingData",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2_clientEventsV1Base64": "ggJPCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCIKTmV2ZXIgbWluZA==",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_6": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_size": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_theme": "SECONDARY_BUTTON",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_themeV2": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_leftIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline_rightIcon": null,
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_decline___typename": "Cta",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData_eventType": "search form/reset confirmation modal view",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"isInOSLExpansion\":true}",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingData___typename": "TrackingData",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingDataV2_clientEventsV1Base64": "ggJBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg=",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_viewTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData_eventType": "search form/reset confirmation modal dismiss",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"surfaceArea\":\"PRO_LIST\",\"isInOSLExpansion\":true}",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingData___typename": "TrackingData",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2_clientEventsV1Base64": "ggJBCgIIAho7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg=",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation_dismissTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_modal_resetCtaWithConfirmation_confirmation___typename": "SearchFormConfirmation",
        "projectDetails_modal_resetCtaWithConfirmation___typename": "SearchFormConfirmationCta",
        "description_7": [
          {
            "text": "Filters",
            "emphasis": [
              "BOLD"
            ],
            "url": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_modal_title___typename": "FormattedText",
        "description_8": [
          {
            "text": "We’ll recommend top pros who match these filters.",
            "emphasis": [],
            "url": null,
            "color": "BLACK300",
            "colorV2": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_modal_subtitle___typename": "FormattedText",
        "title_3": "Save",
        "projectDetails_modal_footerCta_clickTrackingData_eventType": "pro list/project details update cta click",
        "projectDetails_modal_footerCta_clickTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_MODAL\",\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_modal_footerCta_clickTrackingData___typename": "TrackingData",
        "projectDetails_modal_footerCta_clickTrackingDataV2": null,
        "url_7": null,
        "projectDetails_modal_footerCta_size": null,
        "projectDetails_modal_footerCta_theme": null,
        "projectDetails_modal_footerCta_themeV2": null,
        "projectDetails_modal_footerCta_leftIcon": null,
        "projectDetails_modal_footerCta_rightIcon": null,
        "projectDetails_modal_footerCta___typename": "Cta",
        "projectDetails_modal_viewTrackingData_eventType": "pro list/project details view",
        "projectDetails_modal_viewTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"numFilters\":6,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_MODAL\",\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_modal_viewTrackingData___typename": "TrackingData",
        "projectDetails_modal_dismissTrackingData_eventType": "pro list/project details dismiss",
        "projectDetails_modal_dismissTrackingData_kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"clientSource\":\"WEB_MODAL\",\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_modal_dismissTrackingData___typename": "TrackingData",
        "title_4": null,
        "description_9": null,
        "projectDetails_modal___typename": "ProListProjectDetailsModal",
        "projectDetails_clarifyingQuestionsModal_questions": [
          {
            "question": {
              "id": "categoryDisambiguation",
              "question": "Based on your search, we think this is the best match",
              "label": "Other possible matches",
              "singleSelect": {
                "options": [
                  {
                    "id": "122769389996753250",
                    "label": "Electrical and wiring repair",
                    "labelV2": {
                      "segments": [
                        {
                          "text": "Electrical and wiring repair",
                          "emphasis": [],
                          "url": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "image": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "151363177091744006",
                    "label": "Switch and outlet installation",
                    "labelV2": {
                      "segments": [
                        {
                          "text": "Switch and outlet installation",
                          "emphasis": [],
                          "url": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "image": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "212471919713870163",
                    "label": "Switch and outlet repair",
                    "labelV2": {
                      "segments": [
                        {
                          "text": "Switch and outlet repair",
                          "emphasis": [],
                          "url": null,
                          "clickTrackingData": null,
                          "clickTrackingDataV2": null,
                          "__typename": "FormattedTextSegment"
                        }
                      ],
                      "__typename": "FormattedText"
                    },
                    "image": null,
                    "__typename": "Option"
                  }
                ],
                "placeholder": null,
                "value": "122769389996753250",
                "viewTrackingData": {
                  "eventType": "pro list/project details category picker view",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"isMCPL\":false,\"projectPk\":\"594583573496807431\",\"prefilledCategoryPk\":\"122769389996753250\",\"categoryPks\":[\"122769389996753250\",\"151363177091744006\",\"212471919713870163\",\"151361673291145477\"],\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\",\"searchBarQueryPk\":\"594583553105223681\",\"secondView\":false}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "igJZCgIIARADGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAASAFYAGoMCILA1/vB05igCBABeAA=",
                  "__typename": "TrackingDataV2"
                },
                "changeTrackingData": {
                  "eventType": "pro list/project details category change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"isMCPL\":false,\"projectPk\":\"594583573496807431\",\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "changeTrackingDataV2": {
                  "clientEventsV1Base64": "igJXCgIIBBADGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAASAFYAGoMCILA1/vB05igCBAB",
                  "__typename": "TrackingDataV2"
                },
                "__typename": "SingleSelect"
              },
              "type": null,
              "title": null,
              "showAllServicesCta": null,
              "showAllServicesCtaViewTrackingData": null,
              "showFewerServicesCta": null,
              "scrollTrackingData": null,
              "__typename": "CategoryPickerQuestion"
            },
            "bottomText": {
              "segments": [
                {
                  "text": "Not what you’re looking for?",
                  "url": null,
                  "color": null,
                  "colorV2": null,
                  "emphasis": [],
                  "clickAction": null,
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "__typename": "FormattedTextSegment"
                },
                {
                  "text": " ",
                  "url": null,
                  "color": null,
                  "colorV2": null,
                  "emphasis": [],
                  "clickAction": null,
                  "clickTrackingData": null,
                  "clickTrackingDataV2": null,
                  "__typename": "FormattedTextSegment"
                },
                {
                  "text": "Tell us more about your project",
                  "url": null,
                  "color": "BLUE",
                  "colorV2": null,
                  "emphasis": [
                    "BOLD"
                  ],
                  "clickAction": "OPEN_CATEGORY_RECOVERY_MODAL",
                  "clickTrackingData": {
                    "eventType": "pro list/tell us more about your project click",
                    "kvPairsJSON": "{\"searchBarQueryPk\":\"594583553105223681\",\"userQueryPk\":\"594583572254040065\"}",
                    "__typename": "TrackingData"
                  },
                  "clickTrackingDataV2": {
                    "clientEventsV1Base64": "igJZCgIIBBAGGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAASAFYAGoMCILA1/vB05igCBABeAA=",
                    "__typename": "TrackingDataV2"
                  },
                  "__typename": "FormattedTextSegment"
                }
              ],
              "__typename": "FormattedText"
            },
            "skipCta": null,
            "cta": {
              "text": "Next",
              "clickTrackingData": {
                "eventType": "clarifying questions/modal next cta click",
                "kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"questionId\":0,\"eventCategoryPk\":\"122769389996753250\",\"referringScreen\":\"CATEGORY_DISAMBIGUATION\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": {
                "clientEventsV1Base64": "ogJVCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAF4AQ==",
                "__typename": "TrackingDataV2"
              },
              "redirectUrl": null,
              "size": null,
              "theme": null,
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": null,
              "__typename": "Cta"
            },
            "questionEyebrow": null,
            "questionSubtitle": null,
            "__typename": "ProListQuestion"
          },
          {
            "question": {
              "id": "519582815184748572",
              "question": "What kinds of fixtures need work?",
              "label": "Fixture type",
              "multiSelect": {
                "options": [
                  {
                    "id": "389251979141922816",
                    "label": "Outlets",
                    "subLabel": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "389251979242840076",
                    "label": "Wiring",
                    "subLabel": null,
                    "__typename": "Option"
                  },
                  {
                    "id": "389251979351900172",
                    "label": "Lights",
                    "subLabel": null,
                    "__typename": "Option"
                  }
                ],
                "placeholder": "Select answer(s)",
                "value": null,
                "viewTrackingData": {
                  "eventType": "pro list/project details question view",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"questionPk\":\"519582815184748572\",\"questionType\":\"checkbox\",\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "changeTrackingData": {
                  "eventType": "pro list/project details filter change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"visibleFilterIndex\":1,\"questionType\":\"checkbox\",\"isRequired\":false,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "overrideSelectOptionId": null,
                "__typename": "MultiSelect"
              },
              "validator": {
                "atLeast": 0,
                "atMost": 8,
                "minLength": null,
                "maxLength": null,
                "__typename": "SearchFormQuestionValidator"
              },
              "multiSelectType": "CHECKBOX",
              "questionIndex": null,
              "__typename": "SearchFormMultiSelectQuestion"
            },
            "bottomText": null,
            "skipCta": {
              "text": "Skip",
              "clickTrackingData": {
                "eventType": "pro list/project details filter skip",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": null,
              "redirectUrl": null,
              "size": null,
              "theme": "LINK",
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": {
                "type": "CARET_RIGHT",
                "color": "BLUE",
                "colorV2": null,
                "backgroundColor": null,
                "accessibilityLabel": null,
                "__typename": "Icon"
              },
              "__typename": "Cta"
            },
            "cta": {
              "text": "Next",
              "clickTrackingData": {
                "eventType": "pro list/project details single question soft gate click next",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"519582815184748572\",\"isHardGated\":false,\"questionType\":\"checkbox\",\"visibleFilterIndex\":1,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"ctaText\":\"Next\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": {
                "clientEventsV1Base64": "0gJnCgIIBBI7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAgYASCcgPDTlLr7mgcqCGNoZWNrYm94MAFiDAiCwNf7wdOYoAgQAQ==",
                "__typename": "TrackingDataV2"
              },
              "redirectUrl": null,
              "size": null,
              "theme": null,
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": null,
              "__typename": "Cta"
            },
            "questionEyebrow": null,
            "questionSubtitle": null,
            "__typename": "ProListQuestion"
          },
          {
            "question": {
              "id": "544395152212353024",
              "label": "Ceiling height",
              "question": "Approximately how high is your ceiling?",
              "singleSelect": {
                "options": [
                  {
                    "id": "462400979870900224",
                    "label": "Under 8 feet (low ceiling)",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option",
                    "subLabel": null
                  },
                  {
                    "id": "462400979957465098",
                    "label": "8 - 10 feet (standard ceiling)",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option",
                    "subLabel": null
                  },
                  {
                    "id": "462400980040482828",
                    "label": "10 - 14 feet (high ceiling)",
                    "labelV2": null,
                    "image": null,
                    "__typename": "Option",
                    "subLabel": null
                  }
                ],
                "placeholder": "Select answer",
                "value": null,
                "viewTrackingData": {
                  "eventType": "pro list/project details question view",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"questionPk\":\"544395152212353024\",\"questionType\":\"radio\",\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "viewTrackingDataV2": {
                  "clientEventsV1Base64": "igJqCgIIARABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAAKIDAv4ibkIXHBzIFcmFkaW9IAVACWABqDAiCwNf7wdOYoAgQAQ==",
                  "__typename": "TrackingDataV2"
                },
                "changeTrackingData": {
                  "eventType": "pro list/project details filter change",
                  "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"544395152212353024\",\"visibleFilterIndex\":2,\"questionType\":\"radio\",\"isRequired\":false,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\"}",
                  "__typename": "TrackingData"
                },
                "changeTrackingDataV2": {
                  "clientEventsV1Base64": "igJqCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCCAAKIDAv4ibkIXHBzIFcmFkaW9IAVACWABqDAiCwNf7wdOYoAgQAQ==",
                  "__typename": "TrackingDataV2"
                },
                "__typename": "SingleSelect"
              },
              "validator": {
                "atLeast": 0,
                "atMost": 1,
                "minLength": null,
                "maxLength": null,
                "__typename": "SearchFormQuestionValidator"
              },
              "singleSelectType": "RADIO",
              "__typename": "SearchFormSingleSelectQuestion"
            },
            "bottomText": null,
            "skipCta": {
              "text": "Skip",
              "clickTrackingData": {
                "eventType": "pro list/project details filter skip",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"544395152212353024\",\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"isClarifyingQuestionModal\":true,\"userQueryPk\":\"594583572254040065\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": null,
              "redirectUrl": null,
              "size": null,
              "theme": "LINK",
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": {
                "type": "CARET_RIGHT",
                "color": "BLUE",
                "colorV2": null,
                "backgroundColor": null,
                "accessibilityLabel": null,
                "__typename": "Icon"
              },
              "__typename": "Cta"
            },
            "cta": {
              "text": "Next",
              "clickTrackingData": {
                "eventType": "pro list/project details single question soft gate click next",
                "kvPairsJSON": "{\"zipCode\":\"10203\",\"searchRequestPk\":\"594583573495144450\",\"questionPk\":\"544395152212353024\",\"isHardGated\":false,\"questionType\":\"radio\",\"visibleFilterIndex\":2,\"keywordPk\":\"102906937284094959\",\"projectPk\":\"594583573496807431\",\"eventCategoryPk\":\"122769389996753250\",\"ctaText\":\"Next\"}",
                "__typename": "TrackingData"
              },
              "clickTrackingDataV2": {
                "clientEventsV1Base64": "0gJkCgIIBBI7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAgYASCAwL+Im5CFxwcqBXJhZGlvMAJiDAiCwNf7wdOYoAgQAQ==",
                "__typename": "TrackingDataV2"
              },
              "redirectUrl": null,
              "size": null,
              "theme": null,
              "themeV2": null,
              "leftIcon": null,
              "rightIcon": null,
              "__typename": "Cta"
            },
            "questionEyebrow": null,
            "questionSubtitle": null,
            "__typename": "ProListQuestion"
          }
        ],
        "projectDetails_clarifyingQuestionsModal_backButtonCta_text": "Back",
        "projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData_eventType": "clarifying questions/modal back cta click",
        "projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData_kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"questionId\":0,\"eventCategoryPk\":\"122769389996753250\"}",
        "projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingData___typename": "TrackingData",
        "projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingDataV2_clientEventsV1Base64": "ogJTCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAE=",
        "projectDetails_clarifyingQuestionsModal_backButtonCta_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_8": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta_size": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta_theme": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta_themeV2": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta_leftIcon": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta_rightIcon": null,
        "projectDetails_clarifyingQuestionsModal_backButtonCta___typename": "Cta",
        "title_5": "Next",
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData_eventType": "clarifying questions/modal next cta click",
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData_kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"questionId\":0,\"eventCategoryPk\":\"122769389996753250\",\"referringScreen\":\"CLARIFYING_QUESTIONS\"}",
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingData___typename": "TrackingData",
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingDataV2_clientEventsV1Base64": "ogJVCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAF4Aw==",
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_9": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_size": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_theme": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_themeV2": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_leftIcon": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta_rightIcon": null,
        "projectDetails_clarifyingQuestionsModal_nextButtonCta___typename": "Cta",
        "projectDetails_clarifyingQuestionsModal_banner": null,
        "projectDetails_clarifyingQuestionsModal_viewTrackingData_eventType": "clarifying questions/modal view",
        "projectDetails_clarifyingQuestionsModal_viewTrackingData_kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"eventCategoryPk\":\"122769389996753250\",\"userQueryPk\":\"594583572254040065\",\"numQuestionsEligible\":4}",
        "projectDetails_clarifyingQuestionsModal_viewTrackingData___typename": "TrackingData",
        "projectDetails_clarifyingQuestionsModal_dismissTrackingData_eventType": "clarifying questions/modal dismiss",
        "projectDetails_clarifyingQuestionsModal_dismissTrackingData_kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"element\":\"UNKNOWN\",\"eventCategoryPk\":\"122769389996753250\",\"userQueryPk\":\"594583572254040065\"}",
        "projectDetails_clarifyingQuestionsModal_dismissTrackingData___typename": "TrackingData",
        "projectDetails_clarifyingQuestionsModal_completeTrackingData_eventType": "clarifying questions/modal complete",
        "projectDetails_clarifyingQuestionsModal_completeTrackingData_kvPairsJSON": "{\"eventCategoryPk\":\"122769389996753250\",\"keywordPk\":\"102906937284094959\",\"zipCode\":\"10203\",\"projectPk\":\"594583573496807431\",\"searchRequestPk\":\"594583573495144450\",\"numQuestionsEligible\":4,\"userQueryPk\":\"594583572254040065\"}",
        "projectDetails_clarifyingQuestionsModal_completeTrackingData___typename": "TrackingData",
        "projectDetails_clarifyingQuestionsModal___typename": "ProListClarifyingQuestionsModal",
        "projectDetails_headerText": null,
        "projectDetails_categoryName": "Electrical and Wiring Repair",
        "description_10": [
          {
            "text": "Electrical and Wiring Repair",
            "url": null,
            "color": "BLACK",
            "colorV2": null,
            "emphasis": [
              "BOLD"
            ],
            "clickAction": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_headerNavigationText___typename": "FormattedText",
        "url_10": [
          {
            "text": "Change search",
            "url": null,
            "color": "BLUE",
            "colorV2": null,
            "emphasis": [],
            "clickAction": "OPEN_CATEGORY_RECOVERY_MODAL",
            "clickTrackingData": {
              "eventType": "clarifying questions/change search cta click",
              "kvPairsJSON": "{\"searchBarQueryPk\":\"594583553105223681\",\"userQueryPk\":\"594583572254040065\"}",
              "__typename": "TrackingData"
            },
            "clickTrackingDataV2": {
              "clientEventsV1Base64": "ogJTCgIIBBAKGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCFgBYgwIgsDX+8HTmKAIEAE=",
              "__typename": "TrackingDataV2"
            },
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_headerNavigationAction___typename": "FormattedText",
        "id_5": "11000",
        "title_6": "",
        "description_11": "Try sharing new details about your project.",
        "projectDetails_categoryRecovery_question_textBox_placeholder": null,
        "projectDetails_categoryRecovery_question_textBox_value": "Electricians",
        "projectDetails_categoryRecovery_question_textBox_keyboardType": null,
        "count": 10,
        "count_2": 200,
        "projectDetails_categoryRecovery_question_textBox_validator___typename": "TextBoxValidator",
        "projectDetails_categoryRecovery_question_textBox_viewTrackingData_eventType": "pro list/category recovery page view",
        "projectDetails_categoryRecovery_question_textBox_viewTrackingData_kvPairsJSON": "{\"searchBarQueryPk\":\"594583553105223681\",\"userQueryPk\":\"594583572254040065\"}",
        "projectDetails_categoryRecovery_question_textBox_viewTrackingData___typename": "TrackingData",
        "projectDetails_categoryRecovery_question_textBox_viewTrackingDataV2_clientEventsV1Base64": "6glBCgIIARo7CgUxMDIwMxDigrHAwcOK2gEY79f3jYeq5rYBIIeAvfzB05igCDACSIHA8Ku905igCFiBwIGB9tKYoAg=",
        "projectDetails_categoryRecovery_question_textBox_viewTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_categoryRecovery_question_textBox_changeTrackingData_eventType": "pro list/category recovery edit text",
        "projectDetails_categoryRecovery_question_textBox_changeTrackingData_kvPairsJSON": "{\"searchBarQueryPk\":\"594583553105223681\",\"userQueryPk\":\"594583572254040065\"}",
        "projectDetails_categoryRecovery_question_textBox_changeTrackingData___typename": "TrackingData",
        "projectDetails_categoryRecovery_question_textBox_changeTrackingDataV2_clientEventsV1Base64": "6glDCgIIBxACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCA==",
        "projectDetails_categoryRecovery_question_textBox_changeTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_categoryRecovery_question_textBox___typename": "TextBox",
        "projectDetails_categoryRecovery_question_clearTextCta_text": "Clear",
        "projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData_eventType": "pro list/category recovery clear text",
        "projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData_kvPairsJSON": "{\"searchBarQueryPk\":\"594583553105223681\",\"userQueryPk\":\"594583572254040065\"}",
        "projectDetails_categoryRecovery_question_clearTextCta_clickTrackingData___typename": "TrackingData",
        "projectDetails_categoryRecovery_question_clearTextCta_clickTrackingDataV2_clientEventsV1Base64": "6glDCgIIBBABGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCA==",
        "projectDetails_categoryRecovery_question_clearTextCta_clickTrackingDataV2___typename": "TrackingDataV2",
        "url_11": null,
        "projectDetails_categoryRecovery_question_clearTextCta_size": null,
        "projectDetails_categoryRecovery_question_clearTextCta_theme": null,
        "projectDetails_categoryRecovery_question_clearTextCta_themeV2": null,
        "projectDetails_categoryRecovery_question_clearTextCta_leftIcon": null,
        "projectDetails_categoryRecovery_question_clearTextCta_rightIcon": null,
        "projectDetails_categoryRecovery_question_clearTextCta___typename": "Cta",
        "projectDetails_categoryRecovery_question_isMultiLine": null,
        "projectDetails_categoryRecovery_question___typename": "SearchFormTextBoxQuestion",
        "projectDetails_categoryRecovery_cta_text": "Next",
        "projectDetails_categoryRecovery_cta_clickTrackingData_eventType": "clarifying questions/modal next cta click",
        "projectDetails_categoryRecovery_cta_clickTrackingData_kvPairsJSON": "{\"categoryPk\":122769389996753250,\"keywordPk\":102906937284094959,\"zipCode\":\"10203\",\"bucket\":\"\",\"source\":\"HOME_PAGE_SEARCH\",\"questionId\":0,\"eventCategoryPk\":\"122769389996753250\",\"referringScreen\":\"CATEGORY_RECOVERY\"}",
        "projectDetails_categoryRecovery_cta_clickTrackingData___typename": "TrackingData",
        "projectDetails_categoryRecovery_cta_clickTrackingDataV2_clientEventsV1Base64": "ogJFCgIIBBACGjsKBTEwMjAzEOKCscDBw4raARjv1/eNh6rmtgEgh4C9/MHTmKAIMAJIgcDwq73TmKAIWIHAgYH20pigCHgC",
        "projectDetails_categoryRecovery_cta_clickTrackingDataV2___typename": "TrackingDataV2",
        "projectDetails_categoryRecovery_cta_redirectUrl": null,
        "projectDetails_categoryRecovery_cta_size": null,
        "projectDetails_categoryRecovery_cta_theme": null,
        "projectDetails_categoryRecovery_cta_themeV2": null,
        "projectDetails_categoryRecovery_cta_leftIcon": null,
        "projectDetails_categoryRecovery_cta_rightIcon": null,
        "projectDetails_categoryRecovery_cta___typename": "Cta",
        "projectDetails_categoryRecovery_skipCta": null,
        "projectDetails_categoryRecovery_questionEyebrow": null,
        "description_12": [
          {
            "text": "Edit your original search and help us find the right pros for you.",
            "emphasis": [],
            "url": null,
            "color": null,
            "tokenId": null,
            "clickTrackingData": null,
            "clickTrackingDataV2": null,
            "__typename": "FormattedTextSegment"
          }
        ],
        "projectDetails_categoryRecovery_questionSubtitle___typename": "FormattedText",
        "projectDetails_categoryRecovery___typename": "ProListQuestion",
        "projectDetails___typename": "ProListProjectDetails",
        "id_6": "{\"proListType\":\"DEFAULT\",\"keywordPk\":\"102906937284094959\",\"categoryPk\":\"122769389996753250\",\"projectPk\":\"594583573496807431\",\"requestPk\":\"594583573495144450\",\"zipCode\":\"10203\",\"searchFormId\":\"574708616684986382\",\"searchFormAnswers\":[{\"questionID\":\"462400980449918976\",\"textAnswers\":[\"10203\"]}],\"proListReferrer\":\"HOME_PAGE_SEARCH\",\"isNearMePage\":false}",
        "isPlToRfQuickConnect": null,
        "pushpinStyle": false,
        "matchExplanationsProList": null,
        "stickyHeaderCta": null,
        "field__typename": "ProListResponse"
      }
    ]
  }
]
```

## www.accuweather.com

Task: Go to https://www.accuweather.com/ and Show daily weather for New York City.

Hand check: **yes** — The New York result-detail lift includes the 10-Day Weather Forecast, dates, daily conditions and high/low values. A consolidated main-text block preserves values held in div/span elements that paragraph-only extraction would lose.

Collection: planner success=True, timeout=False, 18 attached targets, 20 action markers. Recorder diagnostic count: 16.

Newly eligible origins: none.

SDK signatures:
```python
list_e_6548bb30db89() -> list[Row_e_6548bb30db89]
detail_e_a87f0d742f08(path_4: int, path_6: int, type: str) -> list[Row_e_a87f0d742f08]
detail_e_c07be06713b0(language: str, locationKeys: int, metric: bool) -> list[Row_e_c07be06713b0]
list_e_c238778f1d7d() -> list[Row_e_c238778f1d7d]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = detail_e_a87f0d742f08(path_4=10021, path_6=349727, type='locality')
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.accuweather.com/proof.json`):
```json
[
  {
    "endpoint": "e_a87f0d742f08",
    "request_seq": 115,
    "url": "https://www.accuweather.com/en/us/new-york/10021/weather-forecast/349727?type=locality",
    "rows": [
      {
        "title": "New York, NY Weather Forecast | AccuWeather",
        "headings": [
          "New York, NY",
          "Around the Globe",
          "Hurricane Tracker"
        ],
        "links": [
          {
            "text": "Go Back",
            "href": "https://www.accuweather.com/pwa"
          },
          {
            "text": "For Business",
            "href": "https://afb.accuweather.com"
          },
          {
            "text": "Warnings",
            "href": "https://afb.accuweather.com/accuweather-skyguard"
          }
        ],
        "tables": [],
        "text_blocks": [
          "For Business",
          "|",
          "Warnings"
        ]
      }
    ]
  }
]
```

## www.healthgrades.com

Task: Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH.

Hand check: **yes** — The newly eligible provider-search-api-east-blue.healthgrades.com call uses where=Columbus, OH, what=Optometrist, distances=10 and availability=telehealth. It returns five providers including Dr. Stephanie Pisano and Dr. Danielle Remington. The evidence sample now shows actual provider rows rather than primarily configuration, so mixed content is correctly labelled as readable data.

Collection: planner success=True, timeout=False, 16 attached targets, 45 action markers. Recorder diagnostic count: 14.

Newly eligible origins: https://provider-search-api-east-blue.healthgrades.com, https://zocdoc-api.healthgrades.com.

SDK signatures:
```python
search_e_3508d0b7a72b(category: str, code: str, entityCode: str, hgTrace: bool, highlight: str, isFirstRequest: bool, isFsr: bool, isPsr: bool, mm: str, pageNum: int, pt: str, requestId: str, searchType: str, sessionId: str, sort_provider: str, userLocalTime: str, what: str, where: str) -> list[Row_e_3508d0b7a72b]
list_e_7ddc7227b315() -> list[Row_e_7ddc7227b315]
search_e_7ecb486593a2(availability: str, category: str, code: str, distances: int, entityCode: str, hgTrace: bool, highlight: str, isFirstRequest: bool, isFsr: bool, isPsr: bool, mm: str, pageNum: int, pt: str, requestId: str, searchType: str, sessionId: str, sort_provider: str, userLocalTime: str, what: str, where: str) -> list[Row_e_7ecb486593a2]
suggest_e_bb528ca1fa57(hl: bool, pt: str, term: str) -> list[Row_e_bb528ca1fa57]
list_e_e26fc2c5feed() -> list[Row_e_e26fc2c5feed]
```

Exact SDK-only proof sequence (all calls replayed):
```python
step_1 = search_e_7ecb486593a2(availability='telehealth', category='provider', code='PS609', distances=10, entityCode='PS609', hgTrace=False, highlight='Optometrist', isFirstRequest=False, isFsr=False, isPsr=False, mm='', pageNum=1, pt='39.961960,-83.002983', requestId='R5177ec6b4b55c76dae', searchType='PracticingSpecialty', sessionId='S96e3', sort_provider='bestmatch', userLocalTime='18:06', what='Optometrist', where='Columbus, OH')
```

Proof rows (excerpt; complete rows in `bench/results/atlas/www.healthgrades.com/proof.json`):
```json
[
  {
    "endpoint": "e_7ecb486593a2",
    "request_seq": 274,
    "url": "https://provider-search-api-east-blue.healthgrades.com/api/usearch?where=Columbus%2C%20OH&pt=39.961960%2C-83.002983&sessionId=S96e3&requestId=R5177ec6b4b55c76dae&sort.provider=bestmatch&what=Optometrist&highlight=Optometrist&entityCode=PS609&code=PS609&searchType=PracticingSpecialty&category=provider&hgTrace=false&isPsr=false&isFsr=false&isFirstRequest=false&mm&pageNum=1&userLocalTime=18%3A06&distances=10&availability=telehealth",
    "rows": [
      {
        "acceptsNewPatients": true,
        "telehealthAvailable": true,
        "isTelehealthOnly": false,
        "sponsorHidePhone": false,
        "sponsorHideAddress": false,
        "hasAffirmingCare": false,
        "address_line1": "915 Olentangy River Rd Ste 5000",
        "address_line2": "Columbus, OH 43212",
        "addresses": [
          {
            "address1": "915 Olentangy River Rd Ste 5000",
            "address2": null,
            "officeCode": "X84RCS",
            "officeGuid": "52343858-5343-0000-0000-000000000000",
            "location": {
              "cityName": "Columbus",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Columbus, OH",
              "encodedCityAndState": "Columbus%2C+OH",
              "cityLink": "columbus",
              "stateLink": "oh-ohio",
              "cityStateZipBestMatch": "Columbus, OH 43212",
              "providerCount": 0,
              "displayCityName": "Columbus, OH",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43212",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 39.97632,
                  "longitude": -83.0227,
                  "latLon": "39.97632,-83.0227"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43212",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 39.97632,
                  "longitude": -83.0227,
                  "latLon": "39.97632,-83.0227"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "OH",
              "hasLatLon": true
            },
            "addressCode": null
          }
        ],
        "displayLastName": "Dr. Pisano",
        "medChatRefId": null,
        "title": "Dr. Stephanie Pisano, OD",
        "date": null,
        "hasOasInventoryInTimeframe": false,
        "description": [
          "Optometrist"
        ],
        "syndication": null,
        "distance": 1.4,
        "images": [
          {
            "type": "small",
            "description": "small image",
            "width": 60,
            "height": 80,
            "url": "//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w60h80_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg"
          },
          {
            "type": "medium",
            "description": "medium image",
            "width": 90,
            "height": 120,
            "url": "//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w90h120_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg"
          },
          {
            "type": "large",
            "description": "large image",
            "width": 120,
            "height": 160,
            "url": "//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w120h160_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg"
          }
        ],
        "imagePaths": [
          "//photos.healthgrades.com/img/prov/x/y/l/xylgstp_w90h120_va077ad0f20eff5d62b5f4b38f0438b9912eb506f.jpg"
        ],
        "isOas": false,
        "isOar": false,
        "isHgChoice": null,
        "isPatientFavorite": false,
        "isRecommendedProvider": false,
        "description_2": null,
        "isPremium": false,
        "specialty": "Optometry",
        "id": "PS609",
        "providerSponsorships": null,
        "url": "/providers/stephanie-pisano-xylgstp",
        "gender": "F",
        "count": [
          {
            "displayIcon": "QuoteOpenIcon",
            "groupIdType": 0,
            "isRecentReview": false,
            "isTelehealthLink": false,
            "linkToSection": null,
            "sortOrder": 0,
            "telehealthLink": null,
            "telehealthVendor": null,
            "text": null,
            "title": "Listened/answered questions",
            "trackingId": null,
            "count": 1,
            "positiveCount": 1
          }
        ],
        "attributes": [
          {
            "displayIcon": "TelehealthIcon",
            "title": "Offers Telehealth"
          }
        ],
        "id_2": "XYLGSTP",
        "id_3": "1487068953",
        "description_3": "Fellow of the American Academy of Optometry (FAAO) - estimated only 10% of optometrists hold this accomplishmentFellow of The Scleral Lens Education Soci",
        "primaryOfficeName": null,
        "age": null,
        "availability": null,
        "hasStaticAvailability": false,
        "count_2": 2,
        "count_3": 2,
        "roundedYearsOfExperience": null,
        "rating": 60,
        "rating_2": 3,
        "suppressSurveys": false,
        "rating_3": 6,
        "sponsor_isPdc": null,
        "sponsor_isEpp": null,
        "sponsor_isAffiliated": false,
        "sponsor_featuredHospitalPhoneNumber": null,
        "url_2": null,
        "sponsor_logoUrl": null,
        "description_4": null,
        "sponsor_awardImagePath": null,
        "sponsor_name": null,
        "sponsor_phoneNumber": null,
        "id_4": null,
        "id_5": null,
        "url_3": null,
        "description_5": null,
        "sponsor_ctaText": null,
        "sponsor_bookingCtaText": "Schedule Now",
        "id_6": null,
        "id_7": "X84RCS",
        "displayOffice_rank": "1",
        "displayOffice_type": "Office",
        "id_8": "AD0000BD1739",
        "displayOffice_address": "915 Olentangy River Rd Ste 5000",
        "displayOffice_city": "Columbus",
        "displayOffice_state": "OH",
        "displayOffice_zip": "43212",
        "displayOffice_lat": 39.97632,
        "displayOffice_lng": -83.0227,
        "url_4": "/group-directory/oh-ohio/columbus/ohio-state-havener-eye-institute-eye-and-ear-institute-x84rcs",
        "displayOffice_name": null,
        "displayOffice_officeName": "Ohio State Havener Eye Institute Eye and Ear Institute",
        "displayOffice_isPrimaryOffice": true,
        "displayOffice_distanceInMiles": 1.44,
        "displayOffice_phoneNumbers": [
          "(614) 293-8116"
        ],
        "displayOffice_displayOfficeCityState": "Columbus, OH",
        "isOasApi": null,
        "hasOasAppt": false,
        "count_4": 0,
        "payors": null,
        "id_9": [
          "HPY0000619",
          "HPY900057B",
          "HPY00005A3"
        ],
        "payorNames": [
          "Aetna",
          "Anthem",
          "Anthem Blue Cross Blue Shield"
        ],
        "hasNextDayAppointment": null,
        "id_10": [
          "HGSTCCD80596360085"
        ],
        "hasTopHospital": false,
        "hasSpecialtyExcellenceHospital": false,
        "hasTreatmentExcellenceHospital": false,
        "dearDocApiKey": null,
        "description_6": null,
        "premiumDisplayOasLabel": "call"
      },
      {
        "acceptsNewPatients": false,
        "telehealthAvailable": true,
        "isTelehealthOnly": false,
        "sponsorHidePhone": false,
        "sponsorHideAddress": false,
        "hasAffirmingCare": false,
        "address_line1": "50 McNaughten Rd Ste 200",
        "address_line2": "Columbus, OH 43213",
        "addresses": [
          {
            "address1": "50 McNaughten Rd Ste 200",
            "address2": null,
            "officeCode": "Y2M45R",
            "officeGuid": "344d3259-5235-0000-0000-000000000000",
            "location": {
              "cityName": "Columbus",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Columbus, OH",
              "encodedCityAndState": "Columbus%2C+OH",
              "cityLink": "columbus",
              "stateLink": "oh-ohio",
              "cityStateZipBestMatch": "Columbus, OH 43213",
              "providerCount": 0,
              "displayCityName": "Columbus, OH",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43213",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 39.97957,
                  "longitude": -82.83612,
                  "latLon": "39.97957,-82.83612"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43213",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 39.97957,
                  "longitude": -82.83612,
                  "latLon": "39.97957,-82.83612"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "OH",
              "hasLatLon": true
            },
            "addressCode": null
          },
          {
            "address1": "3200 S Country Club Way",
            "address2": null,
            "officeCode": "X9P6NC",
            "officeGuid": "36503958-434e-0000-0000-000000000000",
            "location": {
              "cityName": "Tempe",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Tempe, AZ",
              "encodedCityAndState": "Tempe%2C+AZ",
              "cityLink": "tempe",
              "stateLink": "az-arizona",
              "cityStateZipBestMatch": "Tempe, AZ 85282",
              "providerCount": 0,
              "displayCityName": "Tempe, AZ",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "AZ",
                "regionName": "Arizona",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Arizona (AZ)",
                "zip": "85282",
                "regionLink": "az-arizona",
                "regionReverseLink": "arizona-az",
                "coordinates": {
                  "latitude": 33.39385,
                  "longitude": -111.90065,
                  "latLon": "33.39385,-111.90065"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "AZ",
                "regionName": "Arizona",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Arizona (AZ)",
                "zip": "85282",
                "regionLink": "az-arizona",
                "regionReverseLink": "arizona-az",
                "coordinates": {
                  "latitude": 33.39385,
                  "longitude": -111.90065,
                  "latLon": "33.39385,-111.90065"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "AZ",
              "hasLatLon": true
            },
            "addressCode": null
          },
          {
            "address1": "25229 S Sun Lakes Blvd Ste 202",
            "address2": null,
            "officeCode": "X8CMCK",
            "officeGuid": "4d433858-4b43-0000-0000-000000000000",
            "location": {
              "cityName": "Sun Lakes",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Sun Lakes, AZ",
              "encodedCityAndState": "Sun+Lakes%2C+AZ",
              "cityLink": "sun-lakes",
              "stateLink": "az-arizona",
              "cityStateZipBestMatch": "Sun Lakes, AZ 85248",
              "providerCount": 0,
              "displayCityName": "Sun Lakes, AZ",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "AZ",
                "regionName": "Arizona",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Arizona (AZ)",
                "zip": "85248",
                "regionLink": "az-arizona",
                "regionReverseLink": "arizona-az",
                "coordinates": {
                  "latitude": 33.21782,
                  "longitude": -111.88441,
                  "latLon": "33.21782,-111.88441"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "AZ",
                "regionName": "Arizona",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Arizona (AZ)",
                "zip": "85248",
                "regionLink": "az-arizona",
                "regionReverseLink": "arizona-az",
                "coordinates": {
                  "latitude": 33.21782,
                  "longitude": -111.88441,
                  "latLon": "33.21782,-111.88441"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "AZ",
              "hasLatLon": true
            },
            "addressCode": null
          }
        ],
        "displayLastName": "Dr. Remington",
        "medChatRefId": null,
        "title": "Dr. Danielle Remington, OD",
        "date": null,
        "hasOasInventoryInTimeframe": false,
        "description": [
          "Optometrist"
        ],
        "syndication": null,
        "distance": 8.9,
        "images": [
          {
            "type": "small",
            "description": "small image",
            "width": 60,
            "height": 80,
            "url": "//photos.healthgrades.com/img/silhouettes/silhouette-female_w60h80_v1.jpg"
          },
          {
            "type": "medium",
            "description": "medium image",
            "width": 90,
            "height": 120,
            "url": "//photos.healthgrades.com/img/silhouettes/silhouette-female_w90h120_v1.jpg"
          },
          {
            "type": "large",
            "description": "large image",
            "width": 120,
            "height": 160,
            "url": "//photos.healthgrades.com/img/silhouettes/silhouette-female_w120h160_v1.jpg"
          }
        ],
        "imagePaths": [
          "//photos.healthgrades.com/img/silhouettes/silhouette-female_w90h120_v1.jpg"
        ],
        "isOas": false,
        "isOar": false,
        "isHgChoice": null,
        "isPatientFavorite": false,
        "isRecommendedProvider": true,
        "description_2": null,
        "isPremium": false,
        "specialty": "Optometry",
        "id": "PS609",
        "providerSponsorships": null,
        "url": "/providers/danielle-remington-xylfxs7",
        "gender": "F",
        "count": [
          {
            "displayIcon": "ClockIcon",
            "groupIdType": 0,
            "isRecentReview": false,
            "isTelehealthLink": false,
            "linkToSection": null,
            "sortOrder": 0,
            "telehealthLink": null,
            "telehealthVendor": null,
            "text": null,
            "title": "Appt. wasn't rushed",
            "trackingId": null,
            "count": 2,
            "positiveCount": 2
          },
          {
            "displayIcon": "QuoteOpenIcon",
            "groupIdType": 0,
            "isRecentReview": false,
            "isTelehealthLink": false,
            "linkToSection": null,
            "sortOrder": 0,
            "telehealthLink": null,
            "telehealthVendor": null,
            "text": null,
            "title": "Listened/answered questions",
            "trackingId": null,
            "count": 2,
            "positiveCount": 2
          },
          {
            "displayIcon": "SpeechBubbleIcon",
            "groupIdType": 0,
            "isRecentReview": false,
            "isTelehealthLink": false,
            "linkToSection": null,
            "sortOrder": 0,
            "telehealthLink": null,
            "telehealthVendor": null,
            "text": null,
            "title": "Explains conditions well",
            "trackingId": null,
            "count": 1,
            "positiveCount": 1
          }
        ],
        "attributes": [
          {
            "displayIcon": "TelehealthIcon",
            "title": "Offers Telehealth"
          }
        ],
        "id_2": "XYLFXS7",
        "id_3": "1780098806",
        "description_3": "Dr. Danielle Remington, OD is an Optometrist who practices in Columbus, OH.",
        "primaryOfficeName": null,
        "age": null,
        "availability": null,
        "hasStaticAvailability": false,
        "count_2": 2,
        "count_3": 2,
        "roundedYearsOfExperience": null,
        "rating": 100,
        "rating_2": 5,
        "suppressSurveys": false,
        "rating_3": 10,
        "sponsor_isPdc": null,
        "sponsor_isEpp": null,
        "sponsor_isAffiliated": false,
        "sponsor_featuredHospitalPhoneNumber": null,
        "url_2": null,
        "sponsor_logoUrl": null,
        "description_4": null,
        "sponsor_awardImagePath": null,
        "sponsor_name": null,
        "sponsor_phoneNumber": null,
        "id_4": null,
        "id_5": null,
        "url_3": null,
        "description_5": null,
        "sponsor_ctaText": null,
        "sponsor_bookingCtaText": "Schedule Now",
        "id_6": null,
        "id_7": "Y2M45R",
        "displayOffice_rank": "4",
        "displayOffice_type": "Office",
        "id_8": "AD0000B6EA50",
        "displayOffice_address": "50 McNaughten Rd Ste 200",
        "displayOffice_city": "Columbus",
        "displayOffice_state": "OH",
        "displayOffice_zip": "43213",
        "displayOffice_lat": 39.97957,
        "displayOffice_lng": -82.83612,
        "url_4": null,
        "displayOffice_name": null,
        "displayOffice_officeName": "Erdey Searcy Eye Group Inc.",
        "displayOffice_isPrimaryOffice": false,
        "displayOffice_distanceInMiles": 8.92,
        "displayOffice_phoneNumbers": [
          "(480) 839-0206"
        ],
        "displayOffice_displayOfficeCityState": "Columbus, OH",
        "isOasApi": null,
        "hasOasAppt": false,
        "count_4": 0,
        "payors": null,
        "id_9": [
          "HPY900056B",
          "HPY00005A3",
          "HPY00006F7"
        ],
        "payorNames": [
          "Aetna",
          "Blue Cross Blue Shield",
          "Blue Cross Blue Shield of Arizona"
        ],
        "hasNextDayAppointment": null,
        "id_10": null,
        "hasTopHospital": false,
        "hasSpecialtyExcellenceHospital": false,
        "hasTreatmentExcellenceHospital": false,
        "dearDocApiKey": null,
        "description_6": null,
        "premiumDisplayOasLabel": "call"
      },
      {
        "acceptsNewPatients": true,
        "telehealthAvailable": true,
        "isTelehealthOnly": false,
        "sponsorHidePhone": false,
        "sponsorHideAddress": false,
        "hasAffirmingCare": false,
        "address_line1": "368 S Hamilton Rd",
        "address_line2": "Gahanna, OH 43230",
        "addresses": [
          {
            "address1": "368 S Hamilton Rd",
            "address2": null,
            "officeCode": "X2P5JT",
            "officeGuid": "35503258-544a-0000-0000-000000000000",
            "location": {
              "cityName": "Gahanna",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Gahanna, OH",
              "encodedCityAndState": "Gahanna%2C+OH",
              "cityLink": "gahanna",
              "stateLink": "oh-ohio",
              "cityStateZipBestMatch": "Gahanna, OH 43230",
              "providerCount": 0,
              "displayCityName": "Gahanna, OH",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43230",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 40.01074,
                  "longitude": -82.86707,
                  "latLon": "40.01074,-82.86707"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "OH",
                "regionName": "Ohio",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Ohio (OH)",
                "zip": "43230",
                "regionLink": "oh-ohio",
                "regionReverseLink": "ohio-oh",
                "coordinates": {
                  "latitude": 40.01074,
                  "longitude": -82.86707,
                  "latLon": "40.01074,-82.86707"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "OH",
              "hasLatLon": true
            },
            "addressCode": null
          },
          {
            "address1": "4244 Virginia Ave",
            "address2": null,
            "officeCode": "U33YKR6",
            "officeGuid": "fc1dcc31-9c63-51aa-9ca2-e702c260b57f",
            "location": {
              "cityName": "Collinsville",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Collinsville, VA",
              "encodedCityAndState": "Collinsville%2C+VA",
              "cityLink": "collinsville",
              "stateLink": "va-virginia",
              "cityStateZipBestMatch": "Collinsville, VA 24078",
              "providerCount": 0,
              "displayCityName": "Collinsville, VA",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "VA",
                "regionName": "Virginia",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Virginia (VA)",
                "zip": "24078",
                "regionLink": "va-virginia",
                "regionReverseLink": "virginia-va",
                "coordinates": {
                  "latitude": 36.73508,
                  "longitude": -79.92627,
                  "latLon": "36.73508,-79.92627"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "VA",
                "regionName": "Virginia",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Virginia (VA)",
                "zip": "24078",
                "regionLink": "va-virginia",
                "regionReverseLink": "virginia-va",
                "coordinates": {
                  "latitude": 36.73508,
                  "longitude": -79.92627,
                  "latLon": "36.73508,-79.92627"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "VA",
              "hasLatLon": true
            },
            "addressCode": null
          },
          {
            "address1": "17304 Chesterfield Airport Rd",
            "address2": null,
            "officeCode": "U32HCTC",
            "officeGuid": "6b03633e-33ce-5fd3-998b-f923579a2d76",
            "location": {
              "cityName": "Chesterfield",
              "neCorner": null,
              "swCorner": null,
              "midpoint": null,
              "cityAndState": "Chesterfield, MO",
              "encodedCityAndState": "Chesterfield%2C+MO",
              "cityLink": "chesterfield",
              "stateLink": "mo-missouri",
              "cityStateZipBestMatch": "Chesterfield, MO 63005",
              "providerCount": 0,
              "displayCityName": "Chesterfield, MO",
              "isStateOnly": false,
              "isTopCity": false,
              "region": {
                "regionAbbreviation": "MO",
                "regionName": "Missouri",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Missouri (MO)",
                "zip": "63005",
                "regionLink": "mo-missouri",
                "regionReverseLink": "missouri-mo",
                "coordinates": {
                  "latitude": 38.66832,
                  "longitude": -90.59843,
                  "latLon": "38.66832,-90.59843"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "locRegion": {
                "regionAbbreviation": "MO",
                "regionName": "Missouri",
                "cities": null,
                "cityInitials": null,
                "isCountry": false,
                "regionDisplay": "Missouri (MO)",
                "zip": "63005",
                "regionLink": "mo-missouri",
                "regionReverseLink": "missouri-mo",
                "coordinates": {
                  "latitude": 38.66832,
                  "longitude": -90.59843,
                  "latLon": "38.66832,-90.59843"
                },
                "nation": "USA",
                "hasProviders": false,
                "supressRegionLink": false,
                "hideFromAutosuggest": false
              },
              "isNeighborhood": false,
              "regionAbbreviation": "MO",
              "hasLatLon": true
            },
            "addressCode": null
          }
        ],
        "displayLastName": "Dr. Brown",
        "medChatRefId": null,
        "title": "Dr. Julie Brown, OD",
        "date": null,
        "hasOasInventoryInTimeframe": false,
        "description": [
          "Optometrist"
        ],
        "syndication": null,
        "distance": 8,
        "images": [
          {
            "type": "small",
            "description": "small image",
            "width": 60,
            "height": 80,
            "url": "//photos.healthgrades.com/img/prov/x/4/l/x4lv2_w60h80_vdaebbba8f5772dd2947c7d60d68da00ee9938f59.jpg"
          },
          {
            "type": "medium",
            "description": "medium image",
            "width": 90,
            "height": 120,
            "url": "//photos.healthgrades.com/img/prov/x/4/l/x4lv2_w90h120_vdaebbba8f5772dd2947c7d60d68da00ee9938f59.jpg"
          },
          {
            "type": "large",
            "description": "large image",
            "width": 120,
            "height": 160,
            "url": "//photos.healthgrades.com/img/prov/x/4/l/x4lv2_w120h160_vdaebbba8f5772dd2947c7d60d68da00ee9938f59.jpg"
          }
        ],
        "imagePaths": [
          "//photos.healthgrades.com/img/prov/x/4/l/x4lv2_w90h120_vdaebbba8f5772dd2947c7d60d68da00ee9938f59.jpg"
        ],
        "isOas": false,
        "isOar": false,
        "isHgChoice": null,
        "isPatientFavorite": false,
        "isRecommendedProvider": true,
        "description_2": null,
        "isPremium": false,
        "specialty": "Optometry",
        "id": "PS609",
        "providerSponsorships": null,
        "url": "/providers/julie-brown-x4lv2",
        "gender": "F",
        "count": [],
        "attributes": [
          {
            "displayIcon": "TelehealthIcon",
            "title": "Offers Telehealth"
          }
        ],
        "id_2": "X4LV2",
        "id_3": "1114254877",
        "description_3": "Dr. Brown was born and raised in Aurora, Ohio. She completed her undergraduate studies in three years at The Ohio State University.  She graduated from The Ohio State University College of Optometry in 2009. \n\nShe enjoys providing eye care for the whole family, including a focus on comprehensive care and ocular disease. Dr. Brown and her husband enjoy traveling, college football, hiking, and spending time with their Golden Retriever, Cash.",
        "primaryOfficeName": null,
        "age": 42,
        "availability": {
          "sameDayAppointments": true,
          "nextDayAppointments": true,
          "eveningAppointments": true,
          "saturdayAppointments": false,
          "hasAny": true
        },
        "hasStaticAvailability": true,
        "count_2": 7,
        "count_3": 3,
        "roundedYearsOfExperience": null,
        "rating": 77.2,
        "rating_2": 3.86,
        "suppressSurveys": false,
        "rating_3": 8,
        "sponsor_isPdc": null,
        "sponsor_isEpp": null,
        "sponsor_isAffiliated": false,
        "sponsor_featuredHospitalPhoneNumber": null,
        "url_2": null,
        "sponsor_logoUrl": null,
        "description_4": null,
        "sponsor_awardImagePath": null,
        "sponsor_name": null,
        "sponsor_phoneNumber": null,
        "id_4": null,
        "id_5": null,
        "url_3": null,
        "description_5": null,
        "sponsor_ctaText": null,
        "sponsor_bookingCtaText": "Schedule Now",
        "id_6": null,
        "id_7": "X2P5JT",
        "displayOffice_rank": "2",
        "displayOffice_type": "Office",
        "id_8": "AD00005EC780",
        "displayOffice_address": "368 S Hamilton Rd",
        "displayOffice_city": "Gahanna",
        "displayOffice_state": "OH",
        "displayOffice_zip": "43230",
        "displayOffice_lat": 40.01074,
        "displayOffice_lng": -82.86707,
        "url_4": null,
        "displayOffice_name": null,
        "displayOffice_officeName": "Pearle Vision #C6515",
        "displayOffice_isPrimaryOffice": false,
        "displayOffice_distanceInMiles": 7.95,
        "displayOffice_phoneNumbers": [
          "(614) 478-7474"
        ],
        "displayOffice_displayOfficeCityState": "Gahanna, OH",
        "isOasApi": null,
        "hasOasAppt": false,
        "count_4": 0,
        "payors": null,
        "id_9": [
          "HPY0000453",
          "HPY000045B",
          "HPY0000625"
        ],
        "payorNames": [
          "Aetna",
          "Anthem Blue Cross Blue Shield",
          "Avesis"
        ],
        "hasNextDayAppointment": true,
        "id_10": [
          "HGST1D7CC8B6490089",
          "HGST17797B36340125",
          "HGST75797B36340148"
        ],
        "hasTopHospital": true,
        "hasSpecialtyExcellenceHospital": false,
        "hasTreatmentExcellenceHospital": false,
        "dearDocApiKey": null,
        "description_6": {
          "isShortened": true,
          "text": "\nWe provide complete eye health & vision examinat",
          "fullText": "\nWe provide complete eye health & vision examinations to the Collinsville, Martinsville, Bassett, & Henry County area! Providing industry-leading vision health to our patients is the pinnacle core value we as your health professionals hold ourselves to at The Eye Site. Holding ourselves to this standard embodies our team to take ownership and pride in knowing that every day we help better our community and the patients we meet. We believe in providing value, quality care, and convenience.\n"
        },
        "premiumDisplayOasLabel": "static"
      }
    ]
  }
]
```

## www.bestbuy.com

Task: Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box.

Hand check: **no** — The planner identifies an open-box Samsung QN900F 8K television, but the captured search HTML lifts to a Loading shell. The generated SDK responses do not retain sufficient product and open-box data to independently establish that result. No success is inferred from the planner text.

Collection: planner success=True, timeout=False, 10 attached targets, 28 action markers. Recorder diagnostic count: 8.

Newly eligible origins: none.

SDK signatures:
```python
search_e_2cdc5e8b9539(id: str, st: str) -> list[Row_e_2cdc5e8b9539]
other_e_60d874683c6b(deviceClass: str, locale: str) -> list[Row_e_60d874683c6b]
other_e_75fc9f5c5d51(deviceClass: str, isBot: bool, surveyId: str) -> list[Row_e_75fc9f5c5d51]
other_e_77353a958f50() -> list[Row_e_77353a958f50]
suggest_e_9d79e53aae89(skuids: str) -> list[Row_e_9d79e53aae89]
other_e_e398499fc579(_lazyHydrate: bool, deviceClass: str, placement: str) -> list[Row_e_e398499fc579]
other_e_ee7c6d71834f(deviceClass: str, placement: str) -> list[Row_e_ee7c6d71834f]
```

Candidate replay rows:
```json
[
  {
    "id": "e_2cdc5e8b9539",
    "function": "search_e_2cdc5e8b9539",
    "origin": "https://www.bestbuy.com",
    "template": "/site/searchpage.jsp?id={id}&st={st}",
    "semantics": "search",
    "response_format": "html-lift",
    "arguments": [
      "pcat17071",
      "Samsung 8K TV"
    ],
    "row_count": 1,
    "rows": [
      {
        "title": "Samsung 8K TV - Best Buy",
        "headings": [],
        "links": [],
        "tables": [],
        "text_blocks": [
          "$(csi.user.businessName) Main Content Loading..."
        ]
      }
    ],
    "ok": true
  },
  {
    "id": "e_9d79e53aae89",
    "function": "suggest_e_9d79e53aae89",
    "origin": "https://www.bestbuy.com",
    "template": "/suggest/v1/fragment/products/www?skuids={skuids}",
    "semantics": "suggest",
    "response_format": "json",
    "arguments": [
      "6613463,6613505,6613456,6613450,6613490,13085295,10786954,6613458,10904885"
    ],
    "row_count": 9,
    "rows": [
      {
        "url": "/product/samsung-85-class-qn990f-series-neo-qled-8k-mini-led-samsungvision-ai-smart-tizen-tv-2025/J3ZYG2VS9P",
        "url_2": "BestBuy_US/images/products/0a8d068c-dc8f-4b0b-8e0d-a16c777d6c31.jpg",
        "description": "Samsung - 85” Class QN990F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025) - Front_Zoom",
        "title": "Samsung - 85” Class QN990F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025)",
        "id": "6613463",
        "rating": "4.0",
        "rating_2": "6"
      },
      {
        "url": "/product/samsung-65-class-qn900f-series-neo-qled-8k-mini-led-samsungvision-ai-smart-tizen-tv-2025/J3ZYG2FFZ5",
        "url_2": "BestBuy_US/images/products/7c293681-7f26-4b2b-b848-5532d99ddc9e.jpg",
        "description": "Samsung - 65” Class QN900F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025) - Front_Zoom",
        "title": "Samsung - 65” Class QN900F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025)",
        "id": "6613505",
        "rating": "4.1",
        "rating_2": "14"
      },
      {
        "url": "/product/samsung-75-class-qn990f-series-neo-qled-8k-mini-led-samsungvision-ai-smart-tizen-tv-2025/J3ZYG2VS92",
        "url_2": "BestBuy_US/images/products/0a8d068c-dc8f-4b0b-8e0d-a16c777d6c31.jpg",
        "description": "Samsung - 75” Class QN990F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025) - Front_Zoom",
        "title": "Samsung - 75” Class QN990F Series Neo QLED 8K Mini LED SamsungVision AI Smart Tizen TV (2025)",
        "id": "6613456",
        "rating": "4.5",
        "rating_2": "10"
      }
    ],
    "ok": true
  }
]
```

## Every Decisions batch

| Host | Audit file | HTTP | Seconds | Input tokens | Estimated USD |
|---|---|---:|---:|---:|---:|
| cookpad.com | batch-0000-1793727869052687852-6dd88d7dba3bcce5.json | 200 | 1.667 | 69786 | $0.007960 |
| cookpad.com | batch-0000-1793728153144627826-afda832f31d10d09.json | 200 | 1.187 | 69786 | $0.007960 |
| cookpad.com | batch-0000-1793729062943636432-fb63339f60c753d8.json | 200 | 0.869 | 75501 | $0.008345 |
| cookpad.com | batch-0000-1793729433635404000-39d70fec83bd4c6c.json | 200 | 1.187 | 76925 | $0.008496 |
| cookpad.com | batch-0000.json | 200 | 1.105 | 46786 | $0.005101 |
| cookpad.com | batch-0001-1793727870265245911-8560c506d2071f7e.json | 200 | 1.199 | 27510 | $0.002916 |
| cookpad.com | batch-0001-1793728153973001987-8560c506d2071f7e.json | 200 | 0.822 | 27510 | $0.002157 |
| cookpad.com | batch-0001.json | 200 | 0.483 | 17346 | $0.001860 |
| umich.edu | batch-0000-1793727875301611019-dbb84f34cc5317d1.json | 200 | 0.948 | 42292 | $0.004516 |
| umich.edu | batch-0000-1793729064168246591-fe023f6317e44d02.json | 200 | 1.157 | 81157 | $0.008669 |
| umich.edu | batch-0001-1793727875997553564-9b19394749dce6b7.json | 200 | 0.644 | 48181 | $0.005285 |
| umich.edu | batch-0001-1793729065293378640-c20a2fd54e272838.json | 200 | 1.109 | 75284 | $0.007924 |
| umich.edu | batch-0002-1793727877155490745-f2546073c36dfb7e.json | 200 | 1.150 | 47784 | $0.005229 |
| umich.edu | batch-0002-1793729066131357879-edb7da6978891395.json | 200 | 0.807 | 80320 | $0.008569 |
| umich.edu | batch-0003-1793727878353206742-62c02fb30d03e792.json | 200 | 1.189 | 36113 | $0.003786 |
| umich.edu | batch-0003-1793729067215883585-9eea0673a7ead096.json | 200 | 0.985 | 39922 | $0.004153 |
| www.accuweather.com | batch-0000-1793728095264987988-1a41086e1a1e95e8.json | 200 | 0.881 | 43114 | $0.004632 |
| www.accuweather.com | batch-0000-1793729251020678216-1860b3ad46ca48a3.json | 200 | 1.912 | 210803 | $0.024765 |
| www.accuweather.com | batch-0001-1793728096650299347-cb2215f3e4546acb.json | 200 | 1.375 | 168317 | $0.020271 |
| www.accuweather.com | batch-0001-1793729253905586177-7200cd3f2e91f69a.json | 200 | 1.658 | 185522 | $0.021562 |
| www.accuweather.com | batch-0002-1793728098525386764-5735f05e063cf062.json | 200 | 1.547 | 153202 | $0.018331 |
| www.accuweather.com | batch-0002-1793729264816159045-88077c8989996fc9.json | 200 | 2.075 | 188063 | $0.007973 |
| www.accuweather.com | batch-0003-1793728101327150785-75b47fdd8264a429.json | 200 | 2.391 | 153099 | $0.004472 |
| www.accuweather.com | batch-0003-1793729274750077695-036663205a93c2dd.json | 200 | 1.951 | 185738 | $0.007740 |
| www.accuweather.com | batch-0004-1793728103498708542-506d64f56e1e7916.json | 200 | 1.733 | 152892 | $0.004452 |
| www.accuweather.com | batch-0004-1793729278510751300-ab03927325d3116b.json | 200 | 1.984 | 190366 | $0.008203 |
| www.accuweather.com | batch-0005-1793728105298869788-0d5fb2e09874bfb8.json | 200 | 1.390 | 154739 | $0.004636 |
| www.accuweather.com | batch-0005-1793729284730108451-b7beb66f6b206e79.json | 200 | 2.008 | 191770 | $0.008343 |
| www.accuweather.com | batch-0006-1793728106801652252-4244c6165b133d2b.json | 200 | 1.092 | 153755 | $0.004538 |
| www.accuweather.com | batch-0006-1793729289847161224-0d093176bc7cb2b0.json | 200 | 1.791 | 193594 | $0.008526 |
| www.accuweather.com | batch-0007-1793728108007246113-783a520dbce61c57.json | 200 | 0.794 | 153123 | $0.004475 |
| www.accuweather.com | batch-0007-1793729294933149949-a34f7a65b0d8aa6d.json | 200 | 1.597 | 192634 | $0.008430 |
| www.accuweather.com | batch-0008-1793728109467023786-8840e2fafe721d43.json | 200 | 0.972 | 153127 | $0.004475 |
| www.accuweather.com | batch-0008-1793729297750664041-8081f27551ea072a.json | 200 | 1.788 | 195186 | $0.008685 |
| www.accuweather.com | batch-0009-1793728111322873540-bee8cd375db48319.json | 200 | 1.425 | 154908 | $0.004653 |
| www.accuweather.com | batch-0009-1793729300369064798-ecad76f7b65a4c0d.json | 200 | 1.366 | 194089 | $0.008575 |
| www.accuweather.com | batch-0010-1793728113969641835-4f007c0be3a242f8.json | 200 | 2.236 | 156254 | $0.004788 |
| www.accuweather.com | batch-0010-1793729303279764948-884c74803cb120ec.json | 200 | 1.475 | 197747 | $0.008941 |
| www.accuweather.com | batch-0011-1793728115975575290-e775cf630d0579e0.json | 200 | 1.597 | 156126 | $0.004775 |
| www.accuweather.com | batch-0011-1793729306107192358-a568ad6460d71d39.json | 200 | 1.667 | 197605 | $0.008927 |
| www.accuweather.com | batch-0012-1793728117594228453-281e2fbbcbcfe88d.json | 200 | 1.206 | 156212 | $0.004784 |
| www.accuweather.com | batch-0012-1793729309093320406-796a3de4346b9656.json | 200 | 1.668 | 186863 | $0.007853 |
| www.accuweather.com | batch-0013-1793728119001918658-de1f6dc20fb7837c.json | 200 | 0.994 | 157322 | $0.004895 |
| www.accuweather.com | batch-0013-1793729316494327512-4f345b53f089de4f.json | 200 | 2.294 | 185311 | $0.007698 |
| www.accuweather.com | batch-0014-1793728120729409253-0b3ac7db06d5973a.json | 200 | 1.311 | 156632 | $0.004826 |
| www.accuweather.com | batch-0014-1793729320458251265-5c6a4fa4086abbd7.json | 200 | 1.422 | 184226 | $0.007589 |
| www.accuweather.com | batch-0015-1793728122171475398-22f4ba90b6a0dfc2.json | 200 | 1.025 | 156300 | $0.004792 |
| www.accuweather.com | batch-0015-1793729326368083738-706af0c15a601db0.json | 200 | 1.997 | 187311 | $0.007898 |
| www.accuweather.com | batch-0016-1793728124081832786-a55d4f659cf6d9bd.json | 200 | 1.495 | 157095 | $0.004872 |
| www.accuweather.com | batch-0016-1793729330445765904-e862770fe3435523.json | 200 | 1.468 | 186850 | $0.007851 |
| www.accuweather.com | batch-0017-1793728125780662956-1ffe162075849903.json | 200 | 1.283 | 157819 | $0.004944 |
| www.accuweather.com | batch-0017-1793729336330515321-849c42c1cfb77704.json | 200 | 2.126 | 203200 | $0.023895 |
| www.accuweather.com | batch-0018-1793728127300798042-c0e43b2345f7ca91.json | 200 | 1.101 | 157640 | $0.004926 |
| www.accuweather.com | batch-0018-1793729339350392660-dbbb6a362cd7f716.json | 200 | 0.983 | 98847 | $0.010889 |
| www.accuweather.com | batch-0019-1793728129373329683-1184722be89065cc.json | 200 | 1.652 | 157078 | $0.004870 |
| www.accuweather.com | batch-0019-1793729340818180674-0801ee5a184ea650.json | 200 | 1.334 | 106857 | $0.011875 |
| www.accuweather.com | batch-0020-1793728131125662851-3513f0d266380592.json | 200 | 1.331 | 157713 | $0.004934 |
| www.accuweather.com | batch-0020-1793729341833169722-07aad63ee498662f.json | 200 | 0.972 | 21329 | $0.002285 |
| www.accuweather.com | batch-0021-1793728133122670642-9aadf45242bfcced.json | 200 | 1.584 | 159001 | $0.005062 |
| www.accuweather.com | batch-0022-1793728135172354118-8437ce238e63935a.json | 200 | 1.635 | 159164 | $0.005079 |
| www.accuweather.com | batch-0023-1793728136652190432-c789dd002a084abd.json | 200 | 1.068 | 158692 | $0.005032 |
| www.accuweather.com | batch-0024-1793728138178634043-69027dc1d997f87a.json | 200 | 1.112 | 159610 | $0.005123 |
| www.accuweather.com | batch-0025-1793728139584930148-998eef3dc3c1a7f4.json | 200 | 0.991 | 154218 | $0.004584 |
| www.accuweather.com | batch-0026-1793728141536332317-d8da3ee987904c09.json | 200 | 1.539 | 152102 | $0.004373 |
| www.accuweather.com | batch-0027-1793728143203861821-cf4b49cc29db70d4.json | 200 | 1.253 | 152053 | $0.004368 |
| www.accuweather.com | batch-0028-1793728144349138923-29a45b4ada63ea21.json | 200 | 0.734 | 153759 | $0.004538 |
| www.accuweather.com | batch-0029-1793728145797572595-6e18a51c5eebaa40.json | 200 | 1.034 | 152011 | $0.004363 |
| www.accuweather.com | batch-0030-1793728147271089599-1f3452717104dc1c.json | 200 | 1.060 | 152610 | $0.004423 |
| www.accuweather.com | batch-0031-1793728149484091418-95e1ca347bf0b223.json | 200 | 1.795 | 153707 | $0.004533 |
| www.accuweather.com | batch-0032-1793728151304772534-d6590cfed93100bc.json | 200 | 1.410 | 154451 | $0.004607 |
| www.accuweather.com | batch-0033-1793728152613335604-b2a1eb750595f6b1.json | 200 | 0.897 | 154201 | $0.004582 |
| www.accuweather.com | batch-0034-1793728154274133892-756e6ba55d07b663.json | 200 | 1.247 | 152748 | $0.004437 |
| www.accuweather.com | batch-0035-1793728155905354684-055b8411d95d6c42.json | 200 | 1.211 | 157063 | $0.018868 |
| www.accuweather.com | batch-0036-1793728157209639817-b882b043502ba5af.json | 200 | 1.163 | 47360 | $0.005148 |
| www.accuweather.com | batch-0037-1793728157755371688-df32c96cdf83ddfc.json | 200 | 0.537 | 39692 | $0.004236 |
| www.accuweather.com | batch-0038-1793728158526651297-2d6b167844993d63.json | 200 | 0.763 | 42477 | $0.004574 |
| www.accuweather.com | batch-0039-1793728159302020521-83ed3b0b999b7c61.json | 200 | 0.764 | 50083 | $0.005533 |
| www.accuweather.com | batch-0040-1793728160504182851-0203342a8fce9c30.json | 200 | 1.184 | 66597 | $0.007585 |
| www.accuweather.com | batch-0041-1793728161389345429-f596baf35bb8660b.json | 200 | 0.877 | 45506 | $0.004944 |
| www.accuweather.com | batch-0042-1793728162397080238-ab6ddf471ac3acdd.json | 200 | 0.999 | 45245 | $0.004931 |
| www.accuweather.com | batch-0043-1793728163291219631-edcc171547125430.json | 200 | 0.843 | 13172 | $0.001470 |
| www.bestbuy.com | batch-0000-1793728164525834838-ab1e39e483848cee.json | 200 | 0.797 | 41838 | $0.004411 |
| www.bestbuy.com | batch-0000-1793728252979225719-6008fe245bfc5fb2.json | 200 | 1.164 | 36569 | $0.003804 |
| www.bestbuy.com | batch-0000-1793729343844991672-e4d12b95c299d396.json | 200 | 0.890 | 77695 | $0.008109 |
| www.bestbuy.com | batch-0001-1793728165591447894-6c3bf779e89f82b5.json | 200 | 1.047 | 36821 | $0.003834 |
| www.bestbuy.com | batch-0001-1793728253770697911-24d094f107f8d85b.json | 200 | 0.782 | 43599 | $0.004719 |
| www.bestbuy.com | batch-0001-1793729345310181458-a4f41281e1da8d47.json | 200 | 1.392 | 83233 | $0.008900 |
| www.bestbuy.com | batch-0002-1793728166568038066-2968feb228536d67.json | 200 | 0.956 | 38947 | $0.004121 |
| www.bestbuy.com | batch-0002-1793728254744734197-e3b4ca6f7c43ca4a.json | 200 | 0.965 | 44847 | $0.004781 |
| www.bestbuy.com | batch-0002-1793729346336754308-e75ace86823f2c55.json | 200 | 0.852 | 83343 | $0.008563 |
| www.bestbuy.com | batch-0003-1793728167753403582-7780420874135851.json | 200 | 1.168 | 42483 | $0.004568 |
| www.bestbuy.com | batch-0003-1793728255653853814-6aea78c5c7fafed2.json | 200 | 0.899 | 40010 | $0.004177 |
| www.bestbuy.com | batch-0003-1793729348032454442-dbc7fb68eb8773b2.json | 200 | 1.143 | 91332 | $0.009899 |
| www.bestbuy.com | batch-0004-1793728168501574644-77be69cc8dee8006.json | 200 | 0.741 | 41324 | $0.004438 |
| www.bestbuy.com | batch-0004-1793728256126092626-150c1cf00adc036b.json | 200 | 0.458 | 37071 | $0.003900 |
| www.bestbuy.com | batch-0004-1793729349184051818-bdb052247aaa6597.json | 200 | 1.110 | 73145 | $0.007632 |
| www.bestbuy.com | batch-0005-1793728169535833414-28dfd2abf921e47a.json | 200 | 1.020 | 48599 | $0.005304 |
| www.bestbuy.com | batch-0005-1793728256713905737-9a35c75142fd3466.json | 200 | 0.580 | 41718 | $0.004444 |
| www.bestbuy.com | batch-0005-1793729350307774498-74a0c81ed001a2e2.json | 200 | 1.094 | 84016 | $0.008951 |
| www.bestbuy.com | batch-0006-1793728170345183567-d9db1f894d422a39.json | 200 | 0.792 | 49757 | $0.005433 |
| www.bestbuy.com | batch-0006-1793728257274614660-9fda144ed4104a53.json | 200 | 0.551 | 42331 | $0.004552 |
| www.bestbuy.com | batch-0006-1793729351726642187-c2194339f0f9f332.json | 200 | 1.332 | 92810 | $0.010079 |
| www.bestbuy.com | batch-0007-1793728171126888712-e9cfd5fa6db782a6.json | 200 | 0.762 | 44208 | $0.004780 |
| www.bestbuy.com | batch-0007-1793728258821550644-a4c5eaf71c76ec10.json | 200 | 1.532 | 47913 | $0.005182 |
| www.bestbuy.com | batch-0007-1793729352761771480-4a39a6589a0b971a.json | 200 | 0.974 | 87839 | $0.009329 |
| www.bestbuy.com | batch-0008-1793728171876901155-5835a2602bbf416c.json | 200 | 0.742 | 50959 | $0.005584 |
| www.bestbuy.com | batch-0008-1793728259665591269-c2728818e7abe0ec.json | 200 | 0.776 | 43081 | $0.004517 |
| www.bestbuy.com | batch-0008-1793729353968143129-63bf77903f1dbd98.json | 200 | 1.156 | 88848 | $0.009444 |
| www.bestbuy.com | batch-0009-1793728172590368305-eec723a9e33a01c7.json | 200 | 0.698 | 42733 | $0.004486 |
| www.bestbuy.com | batch-0009-1793728260768709610-850c30a365021497.json | 200 | 1.038 | 44149 | $0.004697 |
| www.bestbuy.com | batch-0009-1793729355435976873-7d98db1d910d53d8.json | 200 | 1.249 | 77877 | $0.008117 |
| www.bestbuy.com | batch-0010-1793728173430644243-97884430cad22642.json | 200 | 0.818 | 47695 | $0.005128 |
| www.bestbuy.com | batch-0010-1793728261417809153-14ecb67317fd4a3a.json | 200 | 0.613 | 52236 | $0.005734 |
| www.bestbuy.com | batch-0010-1793729356260108757-72ca4292dbe52bec.json | 200 | 0.734 | 16832 | $0.001807 |
| www.bestbuy.com | batch-0011-1793728174334113455-d56b01bbca72695a.json | 200 | 0.871 | 49661 | $0.005407 |
| www.bestbuy.com | batch-0011-1793728262297316218-a167b981e3fd089d.json | 200 | 0.867 | 38923 | $0.004132 |
| www.bestbuy.com | batch-0012-1793728175131635005-6fa1f1dfe101c74b.json | 200 | 0.742 | 44210 | $0.004708 |
| www.bestbuy.com | batch-0012-1793728263437219036-45b881d9b7b85f1e.json | 200 | 1.133 | 47833 | $0.005209 |
| www.bestbuy.com | batch-0013-1793728176195094096-650e778277eddb79.json | 200 | 0.995 | 44329 | $0.003401 |
| www.bestbuy.com | batch-0013-1793728264460120957-e5c9ebe214efd0b5.json | 200 | 1.015 | 45624 | $0.004911 |
| www.bestbuy.com | batch-0014-1793728176445715233-3ead2d5b21758200.json | 200 | 0.211 | 14280 | $0.001742 |
| www.bestbuy.com | batch-0014-1793728265332899246-752cb26920d1a7fa.json | 200 | 0.862 | 41471 | $0.004363 |
| www.bestbuy.com | batch-0015-1793728266509008298-c61e68db019e43b8.json | 200 | 1.158 | 48741 | $0.005268 |
| www.bestbuy.com | batch-0016-1793728267516254149-68974cd71405274e.json | 200 | 0.990 | 49312 | $0.005378 |
| www.bestbuy.com | batch-0017-1793728269260832258-db5fb3a4aa4bdb61.json | 200 | 1.731 | 39924 | $0.004230 |
| www.bestbuy.com | batch-0018-1793728270239322009-168c51c5caa15828.json | 200 | 0.964 | 40499 | $0.004287 |
| www.bestbuy.com | batch-0019-1793728271124482051-8710531102678ce2.json | 200 | 0.867 | 41853 | $0.004469 |
| www.bestbuy.com | batch-0020-1793728271707704087-56e62dde31954027.json | 200 | 0.566 | 42597 | $0.004584 |
| www.bestbuy.com | batch-0021-1793728272547300677-d253a4471a817651.json | 200 | 0.824 | 42300 | $0.004524 |
| www.bestbuy.com | batch-0022-1793728273489746833-99bfa4e7de38edc5.json | 200 | 0.904 | 50226 | $0.005509 |
| www.bestbuy.com | batch-0023-1793728274591480027-fcf0b34f8f207203.json | 200 | 1.073 | 46987 | $0.005137 |
| www.bestbuy.com | batch-0024-1793728275483298010-b9c0516d085a5708.json | 200 | 0.877 | 42015 | $0.004485 |
| www.bestbuy.com | batch-0025-1793728276453707972-492914238a5e386b.json | 200 | 0.949 | 48791 | $0.005309 |
| www.bestbuy.com | batch-0026-1793728277249061689-9a7579476ed2f23a.json | 200 | 0.768 | 42261 | $0.004418 |
| www.bestbuy.com | batch-0027-1793728278048230395-b7b4f0298410e655.json | 200 | 0.755 | 56080 | $0.006254 |
| www.bestbuy.com | batch-0028-1793728278619986823-21fb5ae23a6a2fdd.json | 200 | 0.557 | 41030 | $0.004274 |
| www.bestbuy.com | batch-0029-1793728279462362796-d37c5a3fcb23919e.json | 200 | 0.805 | 50943 | $0.005595 |
| www.bestbuy.com | batch-0030-1793728280242486957-c7ac3dbf24a6a9f6.json | 200 | 0.751 | 44217 | $0.003390 |
| www.bestbuy.com | batch-0031-1793728281052769700-d4301bab192357be.json | 200 | 0.742 | 44344 | $0.003402 |
| www.bestbuy.com | batch-0032-1793728282110814726-7d321518c49bf53c.json | 200 | 1.018 | 50304 | $0.005501 |
| www.bestbuy.com | batch-0033-1793728282363634723-6304d3f31e6276d0.json | 200 | 0.229 | 10253 | $0.001135 |
| www.google.com | batch-0000-1793727879528095215-32c7fb80f4168084.json | 200 | 1.113 | 77439 | $0.008919 |
| www.google.com | batch-0000-1793728253262402863-380a8945edab5551.json | 200 | 1.441 | 102399 | $0.012044 |
| www.google.com | batch-0000-1793729069130634773-b56d98c48d6d193c.json | 200 | 1.710 | 156156 | $0.018205 |
| www.google.com | batch-0000-1793729862556999210-32e65dbfb91b5bb7.json | 200 | 1.427 | 159881 | $0.018595 |
| www.google.com | batch-0001-1793727880003697070-af64bfa6a03d2be3.json | 200 | 0.462 | 20957 | $0.002439 |
| www.google.com | batch-0001-1793728254591771531-f7fdc0c01f9b86d1.json | 200 | 1.317 | 73033 | $0.008520 |
| www.healthgrades.com | batch-0000-1793728177203827798-7071cb7c0676261b.json | 200 | 0.577 | 39843 | $0.004226 |
| www.healthgrades.com | batch-0000-1793729357798323386-1f0d6e598de56c8f.json | 200 | 1.039 | 95741 | $0.010457 |
| www.healthgrades.com | batch-0000-1793729527421772803-c9f5535a477e76fc.json | 200 | 1.296 | 95566 | $0.010435 |
| www.healthgrades.com | batch-0000-1793729718787667247-95653662f646537e.json | 200 | 1.295 | 95001 | $0.010364 |
| www.healthgrades.com | batch-0000-1793729822271305191-93a611e9eb2345d3.json | 200 | 1.586 | 95941 | $0.006484 |
| www.healthgrades.com | batch-0001-1793728178257665255-321301102e10c91e.json | 200 | 1.038 | 58525 | $0.006578 |
| www.healthgrades.com | batch-0001-1793729359989621714-adbbb448e437119a.json | 200 | 2.047 | 92184 | $0.009882 |
| www.healthgrades.com | batch-0001-1793729528664755041-c9a37c1d14d37622.json | 200 | 0.983 | 92010 | $0.009860 |
| www.healthgrades.com | batch-0001-1793729719804700673-d72569181b6ed463.json | 200 | 0.807 | 92093 | $0.009871 |
| www.healthgrades.com | batch-0001-1793729823552103877-d72569181b6ed463.json | 200 | 1.169 | 92093 | $0.006829 |
| www.healthgrades.com | batch-0002-1793728179072177631-32bfe1bd471215f3.json | 200 | 0.801 | 53509 | $0.005888 |
| www.healthgrades.com | batch-0002-1793729362165942099-931654d42a7d5ccc.json | 200 | 1.743 | 89986 | $0.006610 |
| www.healthgrades.com | batch-0002-1793729530771190242-9d32da313bac8407.json | 200 | 1.086 | 89812 | $0.006608 |
| www.healthgrades.com | batch-0002-1793729721596713273-5dcbf4dc709f9bf6.json | 200 | 1.438 | 89895 | $0.006609 |
| www.healthgrades.com | batch-0002-1793729825009759203-5dcbf4dc709f9bf6.json | 200 | 1.096 | 89895 | $0.006609 |
| www.healthgrades.com | batch-0003-1793728179690905539-02c6c313c902d7f1.json | 200 | 0.545 | 54879 | $0.003553 |
| www.healthgrades.com | batch-0003-1793729363319517190-ac072a4b38009289.json | 200 | 0.952 | 89977 | $0.006609 |
| www.healthgrades.com | batch-0003-1793729533908935043-7508f5d52ae7e1fb.json | 200 | 1.105 | 89803 | $0.006607 |
| www.healthgrades.com | batch-0003-1793729722564688587-e3b1a66dfa7a08f4.json | 200 | 0.782 | 89886 | $0.006608 |
| www.healthgrades.com | batch-0003-1793729826196798827-e3b1a66dfa7a08f4.json | 200 | 1.009 | 89886 | $0.006608 |
| www.healthgrades.com | batch-0004-1793728180688956482-3ca7a81e99de554b.json | 200 | 0.927 | 52696 | $0.003335 |
| www.healthgrades.com | batch-0004-1793729364717664158-fa4cd51a329cc2a9.json | 200 | 1.166 | 127550 | $0.014417 |
| www.healthgrades.com | batch-0004-1793729536122915513-75571824a7a71594.json | 200 | 1.471 | 127166 | $0.014369 |
| www.healthgrades.com | batch-0004-1793729724141242671-22a0b6181738e635.json | 200 | 1.385 | 127424 | $0.014401 |
| www.healthgrades.com | batch-0004-1793729827845487070-290e98995268fc2c.json | 200 | 1.462 | 128975 | $0.006926 |
| www.healthgrades.com | batch-0005-1793728181597021675-ffe147b916babf6f.json | 200 | 0.837 | 53426 | $0.003408 |
| www.healthgrades.com | batch-0005-1793729366141286494-0bf8290f49ce82cc.json | 200 | 1.269 | 84940 | $0.009021 |
| www.healthgrades.com | batch-0005-1793729537581076302-fd50b097b6692b6f.json | 200 | 0.897 | 84731 | $0.008995 |
| www.healthgrades.com | batch-0005-1793729725006748995-c715bda7e64b9737.json | 200 | 0.802 | 84845 | $0.009009 |
| www.healthgrades.com | batch-0005-1793729828793745703-c715bda7e64b9737.json | 200 | 0.805 | 84845 | $0.006597 |
| www.healthgrades.com | batch-0006-1793728182814521470-b59e23d15e02f471.json | 200 | 1.146 | 53150 | $0.003381 |
| www.healthgrades.com | batch-0006-1793729367209435842-e54fe3faef3a2225.json | 200 | 0.871 | 83749 | $0.006479 |
| www.healthgrades.com | batch-0006-1793729539655977038-8627c9ad536b1f7c.json | 200 | 1.117 | 83540 | $0.006477 |
| www.healthgrades.com | batch-0006-1793729726293379603-da67c7e3f4f19961.json | 200 | 1.014 | 83654 | $0.006478 |
| www.healthgrades.com | batch-0006-1793729830120325806-da67c7e3f4f19961.json | 200 | 1.134 | 83654 | $0.006478 |
| www.healthgrades.com | batch-0007-1793728183568128706-3c5beab33f1d0f9c.json | 200 | 0.683 | 66677 | $0.007586 |
| www.healthgrades.com | batch-0007-1793729368702859924-adade3c533b8c791.json | 200 | 1.334 | 112748 | $0.012564 |
| www.healthgrades.com | batch-0007-1793729541625648419-483fa910ed4f0df3.json | 200 | 1.218 | 112514 | $0.012535 |
| www.healthgrades.com | batch-0007-1793729727484250607-7fcd458ca90da483.json | 200 | 1.016 | 112713 | $0.012560 |
| www.healthgrades.com | batch-0007-1793729831677254161-bbc62227a1974b45.json | 200 | 1.283 | 113653 | $0.006727 |
| www.healthgrades.com | batch-0008-1793728184080030357-319ef7634eb674d8.json | 200 | 0.496 | 44452 | $0.004808 |
| www.healthgrades.com | batch-0008-1793729369679796901-a1d95f567decd189.json | 200 | 0.901 | 75222 | $0.007849 |
| www.healthgrades.com | batch-0008-1793729542710623782-433e125d01a90b2a.json | 200 | 0.666 | 75206 | $0.007847 |
| www.healthgrades.com | batch-0008-1793729728830204867-16922fcb4fa7be3b.json | 200 | 1.194 | 75318 | $0.007861 |
| www.healthgrades.com | batch-0008-1793729832836650539-16922fcb4fa7be3b.json | 200 | 1.024 | 75318 | $0.006345 |
| www.healthgrades.com | batch-0009-1793728184830350462-f805a3aadd17660a.json | 200 | 0.743 | 37169 | $0.003922 |
| www.healthgrades.com | batch-0009-1793729371399079735-726cc37617eaeae8.json | 200 | 1.395 | 82888 | $0.008841 |
| www.healthgrades.com | batch-0009-1793729544040284414-a00984893ff82029.json | 200 | 1.159 | 82723 | $0.008824 |
| www.healthgrades.com | batch-0009-1793729730483780201-9ffa882ebff9c5d6.json | 200 | 1.471 | 82145 | $0.008744 |
| www.healthgrades.com | batch-0009-1793729834021388261-6afe4d25452f18e8.json | 200 | 1.006 | 82709 | $0.006364 |
| www.healthgrades.com | batch-0010-1793728185557031508-ac45d08a71d74a12.json | 200 | 0.720 | 39209 | $0.004175 |
| www.healthgrades.com | batch-0010-1793729372224673960-7324919ee5eb7b95.json | 200 | 0.616 | 21081 | $0.002262 |
| www.healthgrades.com | batch-0010-1793729545369743972-4608f19b11be2483.json | 200 | 1.260 | 21084 | $0.002263 |
| www.healthgrades.com | batch-0010-1793729731742333128-aed139ca636a55bd.json | 200 | 1.113 | 20122 | $0.002142 |
| www.healthgrades.com | batch-0010-1793729834497527783-a7eb48461a5ec340.json | 200 | 0.419 | 20498 | $0.001581 |
| www.healthgrades.com | batch-0011-1793728186588435348-7c4be705dc771bee.json | 200 | 1.024 | 40426 | $0.004318 |
| www.healthgrades.com | batch-0012-1793728187269716014-c4f70735fcfb2d64.json | 200 | 0.672 | 44854 | $0.004834 |
| www.healthgrades.com | batch-0013-1793728188650565903-3a38439d1759d98a.json | 200 | 1.338 | 44340 | $0.004767 |
| www.healthgrades.com | batch-0014-1793728189670370790-eca26994d2d81eef.json | 200 | 0.974 | 44273 | $0.003227 |
| www.healthgrades.com | batch-0015-1793728190435136782-0d6a52bb41f38e58.json | 200 | 0.719 | 55591 | $0.006199 |
| www.healthgrades.com | batch-0016-1793728191516300247-c850f75bbf0c8693.json | 200 | 1.069 | 44983 | $0.004860 |
| www.healthgrades.com | batch-0017-1793728192397820304-44649b06811b2d6a.json | 200 | 0.855 | 34759 | $0.003692 |
| www.mayoclinic.org | batch-0000-1793727962801486966-f2c0625b7a8db657.json | 200 | 0.498 | 36775 | $0.003829 |
| www.mayoclinic.org | batch-0000-1793729070386634182-b8060460de4a83a1.json | 200 | 1.167 | 87341 | $0.009300 |
| www.mayoclinic.org | batch-0000-1793729433790106447-b5daf7f4b0d2777d.json | 200 | 1.336 | 86850 | $0.009308 |
| www.mayoclinic.org | batch-0000-1793729862351618832-efbc0304d7cf74d6.json | 200 | 1.218 | 88628 | $0.009434 |
| www.mayoclinic.org | batch-0001-1793727963875238669-814fa23123508f74.json | 200 | 1.049 | 55994 | $0.006239 |
| www.mayoclinic.org | batch-0001-1793729071467366388-af2fe74a04f6fab4.json | 200 | 0.958 | 89200 | $0.009434 |
| www.mayoclinic.org | batch-0001-1793729435092568256-f1a9b46438ee626d.json | 200 | 1.217 | 87505 | $0.009177 |
| www.mayoclinic.org | batch-0001-1793729863143427624-0d68e4920777e992.json | 200 | 0.707 | 89217 | $0.009440 |
| www.mayoclinic.org | batch-0002-1793727964871972048-ae814e9f0db9cea0.json | 200 | 0.944 | 40504 | $0.004278 |
| www.mayoclinic.org | batch-0002-1793729072708423655-a89c1c8905c8275e.json | 200 | 1.142 | 87000 | $0.009385 |
| www.mayoclinic.org | batch-0002-1793729436544329271-7bb746c07511a139.json | 200 | 1.256 | 112117 | $0.012489 |
| www.mayoclinic.org | batch-0002-1793729864628294607-8e09a3a298ef6fe8.json | 200 | 1.418 | 96331 | $0.010484 |
| www.mayoclinic.org | batch-0003-1793727966152303301-1e54f9edcf40a7a5.json | 200 | 1.205 | 42102 | $0.004493 |
| www.mayoclinic.org | batch-0003-1793729073798730732-401282eaa68d3a0c.json | 200 | 1.043 | 80930 | $0.008559 |
| www.mayoclinic.org | batch-0003-1793729437425089704-31c29ce27028687d.json | 200 | 0.746 | 83088 | $0.008841 |
| www.mayoclinic.org | batch-0003-1793729865662864860-dff7b84411375e1c.json | 200 | 1.017 | 83837 | $0.008915 |
| www.mayoclinic.org | batch-0004-1793727966679647549-a8192f03e4b8436a.json | 200 | 0.462 | 1496 | $0.000150 |
| www.mayoclinic.org | batch-0004-1793729074790373546-f34f9cda2d6be744.json | 200 | 0.946 | 70461 | $0.007559 |
| www.mayoclinic.org | batch-0004-1793729438280205535-599d7be806d7c349.json | 200 | 0.730 | 79536 | $0.008449 |
| www.mayoclinic.org | batch-0004-1793729866930889628-54ec220ad2edea29.json | 200 | 1.213 | 75130 | $0.007990 |
| www.mayoclinic.org | batch-0005-1793729439057413667-bbef528544ede536.json | 200 | 0.711 | 19285 | $0.002041 |
| www.qatarairways.com | batch-0000-1793727881526276979-8977b77c469b8e84.json | 200 | 1.328 | 60388 | $0.006808 |
| www.qatarairways.com | batch-0000-1793728252793330652-7b8e328f5774b8f1.json | 200 | 0.976 | 61916 | $0.006983 |
| www.qatarairways.com | batch-0000-1793729002027955738-df68e1d161e57fdb.json | 200 | 1.177 | 59371 | $0.006686 |
| www.qatarairways.com | batch-0000.json | 200 | 6.954 | 605172 | $0.149813 |
| www.qatarairways.com | batch-0001-1793727882154439066-e2511a121e636118.json | 200 | 0.618 | 34996 | $0.003640 |
| www.qatarairways.com | batch-0001-1793728253760188035-898c70e71794c35a.json | 200 | 0.955 | 38582 | $0.004096 |
| www.qatarairways.com | batch-0001-1793729002794780171-62e1c201ac79c005.json | 200 | 0.743 | 36523 | $0.003814 |
| www.qatarairways.com | batch-0001.json | 200 | 0.731 | 36396 | $0.003813 |
| www.qatarairways.com | batch-0002-1793727883369238400-6e5b3713ab13f92d.json | 200 | 1.179 | 42402 | $0.004573 |
| www.qatarairways.com | batch-0002-1793728254418072170-6a9ce2079cbbf8f6.json | 200 | 0.648 | 62998 | $0.007129 |
| www.qatarairways.com | batch-0002-1793729003886397689-c533b747235e37a2.json | 200 | 1.056 | 46290 | $0.005033 |
| www.qatarairways.com | batch-0002.json | 200 | 1.016 | 40002 | $0.004274 |
| www.qatarairways.com | batch-0003-1793727884594826956-ce9dc3de87f2d881.json | 200 | 1.188 | 37187 | $0.003897 |
| www.qatarairways.com | batch-0003-1793728255125400841-6b019b66a88d46f4.json | 200 | 0.694 | 38513 | $0.004082 |
| www.qatarairways.com | batch-0003-1793729004758652988-55688204618a690d.json | 200 | 0.825 | 38344 | $0.003999 |
| www.qatarairways.com | batch-0003.json | 400 | 0.202 | 0 | $0.000000 |
| www.qatarairways.com | batch-0004-1793727885819951269-4811ee93f966ec5d.json | 200 | 1.188 | 37743 | $0.003980 |
| www.qatarairways.com | batch-0004-1793728255682190678-0e586a05091c3cc3.json | 200 | 0.548 | 42165 | $0.004537 |
| www.qatarairways.com | batch-0004-1793729005941740261-b6d20f937220da4a.json | 200 | 1.140 | 45408 | $0.004916 |
| www.qatarairways.com | batch-0005-1793727887125907922-a572168ddc7704ca.json | 200 | 1.271 | 56010 | $0.006252 |
| www.qatarairways.com | batch-0005-1793728256901412473-8a4bb91fcb380a0d.json | 200 | 1.212 | 54979 | $0.006135 |
| www.qatarairways.com | batch-0005-1793729006460516347-2cacdf1b9755688a.json | 200 | 0.479 | 38561 | $0.004086 |
| www.qatarairways.com | batch-0006-1793727887683696600-57b9f8198a358505.json | 200 | 0.536 | 37072 | $0.003873 |
| www.qatarairways.com | batch-0006-1793728257714335825-493d30d915720a86.json | 200 | 0.806 | 43503 | $0.004698 |
| www.qatarairways.com | batch-0006-1793729007382148667-d681f114adfc93a9.json | 200 | 0.900 | 39613 | $0.004234 |
| www.qatarairways.com | batch-0007-1793727889200278414-584b06b0d7f0dbb5.json | 200 | 1.494 | 87967 | $0.010269 |
| www.qatarairways.com | batch-0007-1793728258852462990-4e7f30787f307c32.json | 200 | 1.130 | 86391 | $0.010027 |
| www.qatarairways.com | batch-0007-1793729008425080620-5547444cdbd66587.json | 200 | 1.035 | 55653 | $0.006217 |
| www.qatarairways.com | batch-0008-1793727889824568211-823a4695529bf762.json | 200 | 0.587 | 38777 | $0.004107 |
| www.qatarairways.com | batch-0008-1793728259920219546-9ca0228f51c963d7.json | 200 | 1.030 | 70557 | $0.008083 |
| www.qatarairways.com | batch-0008-1793729009367104811-08fee653a08d5aa0.json | 200 | 0.922 | 70857 | $0.008116 |
| www.qatarairways.com | batch-0009-1793727891206996912-c765d2572f82dc91.json | 200 | 1.287 | 45118 | $0.004907 |
| www.qatarairways.com | batch-0009-1793728260774486590-056b8899c1670e43.json | 200 | 0.846 | 42078 | $0.004526 |
| www.qatarairways.com | batch-0009-1793729010522125132-d363b0a909efd1f3.json | 200 | 1.134 | 58748 | $0.006622 |
| www.qatarairways.com | batch-0010-1793727891682814539-d17841ddec27249f.json | 200 | 0.457 | 15324 | $0.001682 |
| www.qatarairways.com | batch-0010-1793728261291237169-568e63da726f9660.json | 200 | 0.484 | 40430 | $0.004319 |
| www.qatarairways.com | batch-0010-1793729011722960426-93e4d39cbb5d7a58.json | 200 | 1.183 | 40125 | $0.004295 |
| www.qatarairways.com | batch-0011-1793728261816005792-769f48c236b15f11.json | 200 | 0.518 | 28511 | $0.002999 |
| www.qatarairways.com | batch-0011-1793729012666844794-40215dc1cc572e75.json | 200 | 0.925 | 46069 | $0.005023 |
| www.qatarairways.com | batch-0012-1793729013782966210-da7d90cc3c540c3c.json | 200 | 1.098 | 62495 | $0.007035 |
| www.qatarairways.com | batch-0013-1793729015056830236-c07abeda048be540.json | 200 | 1.251 | 56889 | $0.006370 |
| www.qatarairways.com | batch-0014-1793729016009274605-d91604853428b508.json | 200 | 0.944 | 39941 | $0.004263 |
| www.qatarairways.com | batch-0015-1793729016706779374-5a91f69e7b8326ec.json | 200 | 0.683 | 42018 | $0.004526 |
| www.qatarairways.com | batch-0016-1793729017303910707-74f5276175b8aa51.json | 200 | 0.577 | 47333 | $0.005158 |
| www.qatarairways.com | batch-0017-1793729018334667117-1a0257d89c93efc4.json | 200 | 0.992 | 37440 | $0.003961 |
| www.qatarairways.com | batch-0018-1793729019240710228-a8742d6b529b9e6b.json | 200 | 0.876 | 33730 | $0.003582 |
| www.recreation.gov | batch-0000-1793727998150300100-d3d8bb0dbc83fa9a.json | 200 | 1.014 | 71348 | $0.008139 |
| www.recreation.gov | batch-0000-1793729160719594774-8b3a5525c6ed49a2.json | 200 | 0.992 | 102837 | $0.011330 |
| www.recreation.gov | batch-0000-1793729862722026955-664d56156b6c07ad.json | 200 | 1.601 | 100053 | $0.010972 |
| www.recreation.gov | batch-0001-1793727999174892755-c87e97c0f7a97331.json | 200 | 0.970 | 64361 | $0.007279 |
| www.recreation.gov | batch-0001-1793729161910025153-736ee8b6f37d1b01.json | 200 | 0.983 | 95210 | $0.010363 |
| www.recreation.gov | batch-0001-1793729863970571988-bfae1abd8cd0909d.json | 200 | 1.106 | 93292 | $0.010123 |
| www.recreation.gov | batch-0002-1793728000235996611-363a89ab88cc49c8.json | 200 | 0.936 | 64417 | $0.003409 |
| www.recreation.gov | batch-0002-1793729163506526288-d8b1dcc7856f0015.json | 200 | 1.134 | 95312 | $0.006499 |
| www.recreation.gov | batch-0002-1793729865000572656-e429a2943e9abd3c.json | 200 | 0.804 | 93367 | $0.006478 |
| www.recreation.gov | batch-0003-1793728001605793752-1f45ff6e0038bcd8.json | 200 | 0.919 | 64404 | $0.003407 |
| www.recreation.gov | batch-0003-1793729164906258636-6314cd7d55e155bf.json | 200 | 1.162 | 95117 | $0.006479 |
| www.recreation.gov | batch-0003-1793729866235050050-3834572a679b7f8e.json | 200 | 1.009 | 93251 | $0.006466 |
| www.recreation.gov | batch-0004-1793728002538437551-be3dc54c6d3c2767.json | 200 | 0.650 | 64679 | $0.003435 |
| www.recreation.gov | batch-0004-1793729166152889852-3a1ad84282e3ab1f.json | 200 | 1.008 | 95193 | $0.006487 |
| www.recreation.gov | batch-0004-1793729867735921044-8e704fecc315954f.json | 200 | 1.068 | 93183 | $0.006460 |
| www.recreation.gov | batch-0005-1793728003636326335-00c8b07ba6842e6d.json | 200 | 0.943 | 64333 | $0.003400 |
| www.recreation.gov | batch-0005-1793729168352874016-138890b231942a00.json | 200 | 1.857 | 216193 | $0.025459 |
| www.recreation.gov | batch-0005-1793729869707791370-91fb11d101f1ff28.json | 200 | 1.738 | 214859 | $0.025282 |
| www.recreation.gov | batch-0006-1793728004876262420-1bb49a1836188f54.json | 200 | 0.981 | 64341 | $0.003401 |
| www.recreation.gov | batch-0006-1793729170325757829-5d1bdc7088d7b9f3.json | 200 | 1.584 | 187002 | $0.021692 |
| www.recreation.gov | batch-0006-1793729872574320887-c86229373c121317.json | 200 | 2.599 | 186942 | $0.021686 |
| www.recreation.gov | batch-0007-1793728005990418060-593bebfd2a49f3c3.json | 200 | 0.756 | 64604 | $0.003427 |
| www.recreation.gov | batch-0007-1793729172465291989-2ba52174c7d4348a.json | 200 | 1.681 | 186817 | $0.007910 |
| www.recreation.gov | batch-0007-1793729875525531344-63326f2183c91097.json | 200 | 2.566 | 186852 | $0.007915 |
| www.recreation.gov | batch-0008-1793728007437387325-396e6b9ab14428b8.json | 200 | 1.028 | 64447 | $0.003412 |
| www.recreation.gov | batch-0008-1793729174574182066-bc9d624f88b3759b.json | 200 | 1.590 | 187017 | $0.007930 |
| www.recreation.gov | batch-0008-1793729877391780064-a9e7d901d8520a9c.json | 200 | 1.478 | 186982 | $0.007928 |
| www.recreation.gov | batch-0009-1793728009025540911-68c5c51cf1b27b90.json | 200 | 1.269 | 64318 | $0.003399 |
| www.recreation.gov | batch-0009-1793729176366839136-26feed35b9080b95.json | 200 | 1.238 | 187002 | $0.007928 |
| www.recreation.gov | batch-0009-1793729879330715473-8a36801748995f9a.json | 200 | 1.556 | 186942 | $0.007924 |
| www.recreation.gov | batch-0010-1793728010851089400-f6ad5c578ba01309.json | 200 | 1.364 | 64744 | $0.007333 |
| www.recreation.gov | batch-0010-1793729178033667551-3138d4d53532d9ae.json | 200 | 1.232 | 186817 | $0.007910 |
| www.recreation.gov | batch-0010-1793729881271382550-249ca47643868c8a.json | 200 | 1.557 | 186852 | $0.007915 |
| www.recreation.gov | batch-0011-1793728012471862746-af5e72c25cd924ef.json | 200 | 0.531 | 36881 | $0.003881 |
| www.recreation.gov | batch-0011-1793729180231835672-6627c9f0a4ea47ae.json | 200 | 1.752 | 187017 | $0.007930 |
| www.recreation.gov | batch-0011-1793729883491324936-c92e8f23b93edd74.json | 200 | 1.790 | 186982 | $0.007928 |
| www.recreation.gov | batch-0012-1793728013415024304-5e38c69d593ef234.json | 200 | 0.918 | 34377 | $0.003578 |
| www.recreation.gov | batch-0012-1793729182071192421-c3d81192d5a67a49.json | 200 | 1.439 | 187002 | $0.007928 |
| www.recreation.gov | batch-0012-1793729885263000236-47d0c8e9d2bd632e.json | 200 | 1.386 | 186942 | $0.007924 |
| www.recreation.gov | batch-0013-1793728014275037744-9eb1e6e1c7a0bf5f.json | 200 | 0.844 | 35456 | $0.003707 |
| www.recreation.gov | batch-0013-1793729183733835567-947d463a897648f6.json | 200 | 1.265 | 186817 | $0.007910 |
| www.recreation.gov | batch-0013-1793729886964687413-5e627018411e6c72.json | 200 | 1.310 | 186852 | $0.007915 |
| www.recreation.gov | batch-0014-1793728015190016673-f1e3889b1de245a9.json | 200 | 0.890 | 36882 | $0.003866 |
| www.recreation.gov | batch-0014-1793729185979076084-6e61de9e1b1170a1.json | 200 | 1.546 | 187075 | $0.021766 |
| www.recreation.gov | batch-0014-1793729888972207200-762afa3e3bbec038.json | 200 | 1.550 | 187703 | $0.021847 |
| www.recreation.gov | batch-0015-1793728015891131694-7bb2ee287dcfd048.json | 200 | 0.671 | 36299 | $0.003807 |
| www.recreation.gov | batch-0015-1793729187350768100-8f5743db7867da94.json | 200 | 1.075 | 68736 | $0.007152 |
| www.recreation.gov | batch-0015-1793729890089787722-a240cdcc12dfd4b9.json | 200 | 0.840 | 71215 | $0.007430 |
| www.recreation.gov | batch-0016-1793728016939623078-ff1cd4c06de85d4b.json | 200 | 1.021 | 42353 | $0.004530 |
| www.recreation.gov | batch-0016-1793729188326272713-fa8da62857cea845.json | 200 | 0.956 | 75072 | $0.007872 |
| www.recreation.gov | batch-0016-1793729890917516525-0eba4fc00085f892.json | 200 | 0.812 | 75956 | $0.007945 |
| www.recreation.gov | batch-0017-1793728017856463132-525b070743ca3811.json | 200 | 0.894 | 38869 | $0.004102 |
| www.recreation.gov | batch-0017-1793729189445271123-d992b24c9b5b81c2.json | 200 | 1.078 | 73271 | $0.007625 |
| www.recreation.gov | batch-0017-1793729892054735873-cec8101a964d2b6b.json | 200 | 1.108 | 73647 | $0.007686 |
| www.recreation.gov | batch-0018-1793728018558428619-77f4b5f0edef1807.json | 200 | 0.661 | 37430 | $0.003931 |
| www.recreation.gov | batch-0018-1793729190517085510-d73bbfe02d48d3bd.json | 200 | 1.037 | 71237 | $0.007446 |
| www.recreation.gov | batch-0018-1793729893256842648-6fc64ddf2f6b9511.json | 200 | 1.166 | 75886 | $0.007995 |
| www.recreation.gov | batch-0019-1793728020161087094-5370aa0f63b59c75.json | 200 | 1.570 | 135893 | $0.016239 |
| www.recreation.gov | batch-0019-1793729191203414259-fc2288ef26fdb1cf.json | 200 | 0.654 | 78476 | $0.008271 |
| www.recreation.gov | batch-0019-1793729894012849580-b35e9c6c8d89d6e4.json | 200 | 0.727 | 76659 | $0.008036 |
| www.recreation.gov | batch-0020-1793728022115047719-d6029aedef7f95d6.json | 200 | 1.604 | 129585 | $0.015453 |
| www.recreation.gov | batch-0020-1793729192354782279-2f8b9e7fef93130b.json | 200 | 1.124 | 88695 | $0.009569 |
| www.recreation.gov | batch-0020-1793729895260515598-0d8c5ab8a23965ec.json | 200 | 1.192 | 84241 | $0.008973 |
| www.recreation.gov | batch-0021-1793728023876458623-b9c446f0d36acb2a.json | 200 | 1.234 | 129410 | $0.003961 |
| www.recreation.gov | batch-0021-1793729193493485969-50ae28488532f3ab.json | 200 | 1.071 | 77947 | $0.008131 |
| www.recreation.gov | batch-0021-1793729896295111211-1052a1dac92b5269.json | 200 | 0.984 | 76243 | $0.007961 |
| www.recreation.gov | batch-0022-1793728025854709217-52b390fa0909e1a0.json | 200 | 1.262 | 129805 | $0.004001 |
| www.recreation.gov | batch-0022-1793729195331705866-036c9be583e17e31.json | 200 | 1.714 | 174165 | $0.020251 |
| www.recreation.gov | batch-0022-1793729898040291920-9ac8e8f9d636b726.json | 200 | 1.603 | 174439 | $0.020293 |
| www.recreation.gov | batch-0023-1793728027273274188-63deb6fe03e3678a.json | 200 | 0.807 | 130455 | $0.004066 |
| www.recreation.gov | batch-0023-1793729197280923919-e53a13d2cca29004.json | 200 | 1.690 | 159223 | $0.018417 |
| www.recreation.gov | batch-0023-1793729900862024845-224dd8c47d0b68e5.json | 200 | 1.938 | 159159 | $0.018409 |
| www.recreation.gov | batch-0024-1793728029691216184-a54423ef6c339ff1.json | 200 | 2.014 | 130643 | $0.004084 |
| www.recreation.gov | batch-0024-1793729199791350062-22c6d01f926f430c.json | 200 | 1.748 | 160305 | $0.007051 |
| www.recreation.gov | batch-0024-1793729903205450075-3aa18fcad4b374dd.json | 200 | 1.249 | 160375 | $0.007062 |
| www.recreation.gov | batch-0025-1793728031774818567-d2f72b8deb684f1d.json | 200 | 1.577 | 130569 | $0.004077 |
| www.recreation.gov | batch-0025-1793729201948338068-4682709d9dafe96d.json | 200 | 1.433 | 161399 | $0.007160 |
| www.recreation.gov | batch-0025-1793729906606896697-4cb108b87d3451da.json | 200 | 1.308 | 161372 | $0.007162 |
| www.recreation.gov | batch-0026-1793728033410218824-6c0931b66873de94.json | 200 | 0.944 | 130498 | $0.004070 |
| www.recreation.gov | batch-0026-1793729204118449340-47b18dfcdbde0c9c.json | 200 | 1.428 | 160808 | $0.007101 |
| www.recreation.gov | batch-0026-1793729909112953637-fef38c1a6ab3c611.json | 200 | 1.489 | 160654 | $0.007090 |
| www.recreation.gov | batch-0027-1793728034978348395-93753bfbfb745ae1.json | 200 | 1.194 | 129935 | $0.004014 |
| www.recreation.gov | batch-0027-1793729206525412781-5e4886072afcb1de.json | 200 | 1.688 | 159887 | $0.007009 |
| www.recreation.gov | batch-0027-1793729911692749733-74eb5f9fe9baa4a0.json | 200 | 1.077 | 159798 | $0.007005 |
| www.recreation.gov | batch-0028-1793728036680574100-9c43578f772def17.json | 200 | 1.221 | 129896 | $0.004010 |
| www.recreation.gov | batch-0028-1793729208713742405-72acf66f3c86c773.json | 200 | 1.481 | 160432 | $0.007063 |
| www.recreation.gov | batch-0028-1793729914587585875-3e58d168fcd3cb25.json | 200 | 1.745 | 160395 | $0.007064 |
| www.recreation.gov | batch-0029-1793728038186365017-6d61e1c0cae57341.json | 200 | 1.116 | 129717 | $0.003992 |
| www.recreation.gov | batch-0029-1793729210648121447-f2963a045a3b3edf.json | 200 | 1.215 | 160010 | $0.007021 |
| www.recreation.gov | batch-0029-1793729918671679877-b1b8fd713589f25b.json | 200 | 1.481 | 160002 | $0.007025 |
| www.recreation.gov | batch-0030-1793728040666146911-0166dd10f5ac93c4.json | 200 | 1.308 | 130040 | $0.004024 |
| www.recreation.gov | batch-0030-1793729213058225466-e204be95eae42d12.json | 200 | 1.700 | 160393 | $0.007059 |
| www.recreation.gov | batch-0030-1793729921607129122-f4fe3b0a8bbbd2c1.json | 200 | 1.640 | 160301 | $0.007055 |
| www.recreation.gov | batch-0031-1793728043062416748-5dc30ff761b44411.json | 200 | 1.379 | 130176 | $0.004038 |
| www.recreation.gov | batch-0031-1793729215039118236-07f9f416309d9f6f.json | 200 | 1.274 | 160121 | $0.007032 |
| www.recreation.gov | batch-0031-1793729924679174685-eb82156beaa71ca3.json | 200 | 1.627 | 160099 | $0.007035 |
| www.recreation.gov | batch-0032-1793728044327921229-0d3b55cf2fc7c855.json | 200 | 0.921 | 129921 | $0.004012 |
| www.recreation.gov | batch-0032-1793729217778917093-b9e1c8b43c5469d5.json | 200 | 2.037 | 159604 | $0.006981 |
| www.recreation.gov | batch-0032-1793729927535589033-c14447dd7170c631.json | 200 | 1.756 | 159549 | $0.006980 |
| www.recreation.gov | batch-0033-1793728045720337516-17c54c5f7994cfe6.json | 200 | 1.047 | 129950 | $0.004015 |
| www.recreation.gov | batch-0033-1793729220508835060-4cd83b831314e301.json | 200 | 1.990 | 159304 | $0.006951 |
| www.recreation.gov | batch-0033-1793729930554612245-9a194e21d539b188.json | 200 | 1.411 | 159202 | $0.006945 |
| www.recreation.gov | batch-0034-1793728047468135707-87815772f1d4a95f.json | 200 | 1.397 | 130082 | $0.004028 |
| www.recreation.gov | batch-0034-1793729222861518717-a67350520bd4a8f8.json | 200 | 1.283 | 159508 | $0.006971 |
| www.recreation.gov | batch-0034-1793729934443820670-5ff0401590bb55dc.json | 200 | 2.152 | 159456 | $0.006970 |
| www.recreation.gov | batch-0035-1793728048708768451-f25719ca3143d16e.json | 200 | 0.885 | 130023 | $0.004022 |
| www.recreation.gov | batch-0035-1793729224999939703-e9711c07009dcdbd.json | 200 | 1.428 | 159361 | $0.006956 |
| www.recreation.gov | batch-0035-1793729937509773744-8956e493b96c9693.json | 200 | 1.461 | 159318 | $0.006957 |
| www.recreation.gov | batch-0036-1793728050148655909-4e74024bad11489f.json | 200 | 1.029 | 129912 | $0.004011 |
| www.recreation.gov | batch-0036-1793729227003260466-da6e8e65d5c260fc.json | 200 | 1.284 | 159298 | $0.006950 |
| www.recreation.gov | batch-0036-1793729940274521109-f87eed7239ac0f97.json | 200 | 1.539 | 159273 | $0.006952 |
| www.recreation.gov | batch-0037-1793728051538991320-cc8118068836d662.json | 200 | 1.021 | 130002 | $0.004020 |
| www.recreation.gov | batch-0037-1793729229296597578-b171cd773aa1cbbb.json | 200 | 1.576 | 160600 | $0.007080 |
| www.recreation.gov | batch-0037-1793729942628122288-7810719aae3eada2.json | 200 | 1.663 | 160495 | $0.007074 |
| www.recreation.gov | batch-0038-1793728052753817282-1a00a561b5c751d7.json | 200 | 0.859 | 129692 | $0.003989 |
| www.recreation.gov | batch-0038-1793729231476268530-47781ca67a9e8419.json | 200 | 1.431 | 159579 | $0.006978 |
| www.recreation.gov | batch-0038-1793729944541323205-fe74c01edccfd332.json | 200 | 1.220 | 159518 | $0.006977 |
| www.recreation.gov | batch-0039-1793728053797641475-ae4c66414141a243.json | 200 | 0.689 | 129699 | $0.003990 |
| www.recreation.gov | batch-0039-1793729234444684620-1b40bc04800d403c.json | 200 | 2.207 | 173403 | $0.020211 |
| www.recreation.gov | batch-0039-1793729946698460796-e7cec4262591f591.json | 200 | 1.454 | 173110 | $0.020155 |
| www.recreation.gov | batch-0040-1793728055351182656-eef58f8d4c6170fd.json | 200 | 1.208 | 129525 | $0.003973 |
| www.recreation.gov | batch-0040-1793729236025268878-45ff969fd831c4c1.json | 200 | 1.073 | 27209 | $0.002898 |
| www.recreation.gov | batch-0040-1793729947888001814-04f03a40f59f4ff4.json | 200 | 1.052 | 17181 | $0.001823 |
| www.recreation.gov | batch-0041-1793728057021314116-dbab00cc55f25790.json | 200 | 1.323 | 129487 | $0.003969 |
| www.recreation.gov | batch-0042-1793728058574801646-fd96387f7929389e.json | 200 | 1.187 | 129595 | $0.003980 |
| www.recreation.gov | batch-0043-1793728059809224024-73a7982a5a80bd9e.json | 200 | 0.869 | 129722 | $0.003992 |
| www.recreation.gov | batch-0044-1793728061386167202-583a513d1cd11fd9.json | 200 | 1.097 | 129586 | $0.003979 |
| www.recreation.gov | batch-0045-1793728063028988273-07013e7b4c98cc04.json | 200 | 1.241 | 129536 | $0.003974 |
| www.recreation.gov | batch-0046-1793728064222973946-4a47ac90a4d1525e.json | 200 | 0.848 | 129486 | $0.003969 |
| www.recreation.gov | batch-0047-1793728066041083916-a4ca833846767e0e.json | 200 | 1.472 | 129632 | $0.003983 |
| www.recreation.gov | batch-0048-1793728067288821151-905eea6e10fb41fc.json | 200 | 0.900 | 130636 | $0.004084 |
| www.recreation.gov | batch-0049-1793728068938974003-0c9ea9887c24a9e4.json | 200 | 1.298 | 129661 | $0.003986 |
| www.recreation.gov | batch-0050-1793728070857606529-5d6f1cbc1e08a066.json | 200 | 1.574 | 129686 | $0.003989 |
| www.recreation.gov | batch-0051-1793728072185348408-21e368e9fa8f34f7.json | 200 | 0.941 | 129666 | $0.003987 |
| www.recreation.gov | batch-0052-1793728073603966301-9595fc12fcf5f13b.json | 200 | 1.066 | 137373 | $0.016426 |
| www.recreation.gov | batch-0053-1793728074598925110-f1f8babdbebad9a1.json | 200 | 0.953 | 15869 | $0.001638 |
| www.stubhub.com | batch-0000-1793727893339280502-c1694ae853f1e073.json | 200 | 1.384 | 43904 | $0.004760 |
| www.stubhub.com | batch-0000-1793729075964423975-99a006f605d4c583.json | 200 | 0.966 | 82947 | $0.008915 |
| www.stubhub.com | batch-0001-1793727894187089362-65e9b48e320af0bb.json | 200 | 0.812 | 41506 | $0.004413 |
| www.stubhub.com | batch-0001-1793729076942412799-88801c320cbfdff5.json | 200 | 0.943 | 78632 | $0.008363 |
| www.stubhub.com | batch-0002-1793727895276910873-71cbf1aca6706f5a.json | 200 | 1.059 | 40300 | $0.004293 |
| www.stubhub.com | batch-0002-1793729077584582560-24f1be8a73920383.json | 200 | 0.603 | 75845 | $0.007977 |
| www.stubhub.com | batch-0003-1793727895832650915-67bb112c7bd222ab.json | 200 | 0.537 | 39588 | $0.004230 |
| www.stubhub.com | batch-0003-1793729078677086978-51d3fc239ad5dfa4.json | 200 | 1.051 | 83411 | $0.008980 |
| www.stubhub.com | batch-0004-1793727896955220878-d72e7b8f602bc0d0.json | 200 | 1.092 | 37443 | $0.003963 |
| www.stubhub.com | batch-0004-1793729079350385828-cb21c725e8b1d44e.json | 200 | 0.648 | 8782 | $0.000955 |
| www.stubhub.com | batch-0005-1793727897653257882-535f20c1cbaa8275.json | 200 | 0.665 | 36927 | $0.003901 |
| www.stubhub.com | batch-0006-1793727898670259383-5c628dde194b7623.json | 200 | 0.999 | 41570 | $0.004472 |
| www.stubhub.com | batch-0007-1793727899258832342-3a79ac8b2275eecb.json | 200 | 0.530 | 41341 | $0.004389 |
| www.stubhub.com | batch-0008-1793727900306030158-b4a3c92f34bf9e29.json | 200 | 0.921 | 44443 | $0.004836 |
| www.stubhub.com | batch-0009-1793727900905233171-9fac8b22c6d62e9b.json | 200 | 0.586 | 37220 | $0.003928 |
| www.stubhub.com | batch-0010-1793727901241382865-d271f77f2236863e.json | 200 | 0.311 | 6406 | $0.000709 |
| www.theweathernetwork.com | batch-0000-1793727917428005001-1f1c585e148705d3.json | 200 | 0.849 | 38551 | $0.004077 |
| www.theweathernetwork.com | batch-0000-1793729080756868222-7dd8b424314f33a3.json | 200 | 1.247 | 81489 | $0.008667 |
| www.theweathernetwork.com | batch-0001-1793727918624015930-ede883f554af286b.json | 200 | 1.174 | 44704 | $0.004824 |
| www.theweathernetwork.com | batch-0001-1793729081943366421-6ffc10ea9c807915.json | 200 | 1.137 | 78320 | $0.008289 |
| www.theweathernetwork.com | batch-0002-1793727919508261848-87a19d2b438c5b8f.json | 200 | 0.867 | 41659 | $0.004466 |
| www.theweathernetwork.com | batch-0002-1793729082839783822-8b224d2fd07a8ffd.json | 200 | 0.866 | 78201 | $0.008294 |
| www.theweathernetwork.com | batch-0003-1793727920747527747-ec105d06268f8603.json | 200 | 1.209 | 38097 | $0.004010 |
| www.theweathernetwork.com | batch-0003-1793729084402496702-21780d861c5e3073.json | 200 | 1.546 | 89828 | $0.009711 |
| www.theweathernetwork.com | batch-0004-1793727921894328337-60138fbceee1d579.json | 200 | 1.116 | 41775 | $0.004484 |
| www.theweathernetwork.com | batch-0004-1793729085618185764-31de92080e978311.json | 200 | 1.162 | 90357 | $0.009788 |
| www.theweathernetwork.com | batch-0005-1793727922913611475-3b0793b36225dfef.json | 200 | 0.999 | 41860 | $0.004467 |
| www.theweathernetwork.com | batch-0005-1793729087232981360-e6bd33f6c96db41c.json | 200 | 1.564 | 77145 | $0.008169 |
| www.theweathernetwork.com | batch-0006-1793727923909901745-36fe1a0272a2eb63.json | 200 | 0.979 | 40390 | $0.004304 |
| www.theweathernetwork.com | batch-0006-1793729088278298556-9797fe9114580f98.json | 200 | 1.024 | 78403 | $0.008297 |
| www.theweathernetwork.com | batch-0007-1793727924554699583-5fafb391cbe9a24c.json | 200 | 0.611 | 58218 | $0.006509 |
| www.theweathernetwork.com | batch-0007-1793729088706222234-2d240d6ea198c614.json | 200 | 0.395 | 20111 | $0.002132 |
| www.theweathernetwork.com | batch-0008-1793727925192282435-bcdae9fe587892db.json | 200 | 0.616 | 37027 | $0.003872 |
| www.theweathernetwork.com | batch-0009-1793727926550270964-5bc9be810af93a2b.json | 200 | 1.216 | 46477 | $0.005065 |
| www.theweathernetwork.com | batch-0010-1793727927286645498-4d025b7cd4481795.json | 200 | 0.719 | 47523 | $0.005183 |
| www.theweathernetwork.com | batch-0011-1793727928260947398-c0bb7bb4024700b3.json | 200 | 0.901 | 38883 | $0.004116 |
| www.theweathernetwork.com | batch-0012-1793727929608892527-a0b9cb7b17f27caf.json | 200 | 1.324 | 39154 | $0.004136 |
| www.theweathernetwork.com | batch-0013-1793727930614111145-5f1bbf55237b4511.json | 200 | 0.976 | 44937 | $0.004877 |
| www.theweathernetwork.com | batch-0014-1793727931154220204-364677b876650077.json | 200 | 0.519 | 44986 | $0.004871 |
| www.thumbtack.com | batch-0000-1793728076288060700-158014a5c97e8e93.json | 200 | 1.195 | 36485 | $0.003826 |
| www.thumbtack.com | batch-0000-1793729374129935283-cbc3ca094f6d7772.json | 200 | 1.354 | 74675 | $0.007876 |
| www.thumbtack.com | batch-0001-1793728077138436618-8b24b9918a36eaaa.json | 200 | 0.844 | 45789 | $0.004980 |
| www.thumbtack.com | batch-0001-1793729375322481303-952839a1bb01094b.json | 200 | 1.163 | 89932 | $0.009564 |
| www.thumbtack.com | batch-0002-1793728078269681262-28e3a3909d3d8f39.json | 200 | 1.112 | 38549 | $0.004085 |
| www.thumbtack.com | batch-0002-1793729376340236618-625febb6c08f9e58.json | 200 | 0.844 | 87882 | $0.009251 |
| www.thumbtack.com | batch-0003-1793728079173845479-78681961873142f3.json | 200 | 0.882 | 20259 | $0.002111 |
| www.thumbtack.com | batch-0003-1793729377673797675-5ff3503ce28889bc.json | 200 | 0.872 | 94210 | $0.010279 |
| www.thumbtack.com | batch-0004-1793729378949669127-cee58f3ee4b3ceb1.json | 200 | 1.228 | 82543 | $0.008841 |
| www.thumbtack.com | batch-0005-1793729379844717715-e93a895a4c023288.json | 200 | 0.866 | 60775 | $0.006381 |
