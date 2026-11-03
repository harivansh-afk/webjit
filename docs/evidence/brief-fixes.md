# Brief, lift, and feedback fixes

Date: 2026-11-03. Live implementation: 5c0fe60, based on 11ac486. Final code/test revision: 3995bfa (only the SVG fixture length assertion changed after the live run).
Worktree: .worktrees/brief-fixes; branch: brief-fixes.

## Per-file changes

- crates/lift/src/lib.rs: cap names at 120 characters, hrefs at 100, and lines at 300; discard data hrefs; skip lines that do not fit and continue. Show dialogs first within a shared half-budget, then main content, then remaining content. Name dialogs in structure metadata, fold popup options after eight, and show form controls before expanded value groups. Prefer visible descriptions/text for price-range checkbox names.
- crates/core/src/lib.rs: rank five distinct hints by exact/substring/word/near-spelling similarity before dialog/main/form membership. Preserve popup-button and combobox roles in prose. Verify block metadata against titles, headings, and interactive-node counts; exclude listing links and Unit 403.
- crates/program/src/executor.rs: retain full role/name identities for refs shown in each brief. Check a fresh tree before each ref action, including later batch actions; deopt on changed identity without clicking or dismissing dialogs.
- cli/src/run.rs: reject single-token answers, short digit-free labels for result-seeking goals, and control dumps even when several controls share a line. Apply validation to registry replay; seed and refresh brief ref identities.
- crates/lift/tests/brief_regressions.rs, core/run unit tests, crates/program/tests/executor.rs: diagnosis regressions, including a recycled ref that must cause zero clicks.

cli/src/surface.rs and crates/settle are unchanged by this branch. Coordinate and lazy-dialog settle fixes belong to the concurrent job.

## Controlled brief comparisons

Each pair uses the same captured tree with a 1,500-token (6,000-byte) budget and interactive-only disabled, matching run briefs. Before uses structure/compact/render extracted from 11ac486:crates/lift/src/lib.rs; after uses this branch. Sizes include metadata and omission messages.

Macy's and Houston were captured live with snapshot --raw in session brief-fixes. Houston's dialog opened through bdu. Macy's #filter was opened with a direct CDP DOM click solely to capture dialog evidence past the known coordinate bug; this was not part of a benchmark run.

Cars.com served a Cloudflare security challenge during capture. Its results comparison reconstructs the typed tree from the diagnosis's saved /tmp/diag-cars-results.full, preserving refs, roles, names, values, hrefs, states, and order. This is historical fixture evidence, not a successful live visit.

| Capture | Before bytes | After bytes | Characters before → after |
| --- | ---: | ---: | ---: |
| Macy's Filter dialog | 5966 | 5999 | 5966 → 5985 |
| Houston All Filters dialog | 1897 | 5991 | 1875 → 5925 |
| Houston listings | 1877 | 5995 | 1855 → 5967 |
| Cars.com results (diagnosis fixture) | 5993 | 5990 | 5993 → 5986 |

Houston now reaches listing cards beyond the Google SVG. Its dialog shows Max Price (line 13), Move-In Date, minimum square feet (line 65), and See Results (line 74). Macy's exposes the entire Filter dialog, including Color, Price, Material, and View items, before navigation. Cars.com now includes Cylinders at line 84; it was absent from the old brief.

The temporary Rust comparison runner called old and new compact functions on the same Tree using tree_from_raw. Raw captures and comparison outputs are /tmp/brief-fixes-{site}.raw.json and /tmp/brief-fixes-{site}.{before,after}. The live cars challenge is /tmp/brief-fixes-cars.raw.json.

Capture commands (the baseline binary was /home/rathi/Documents/Git/browser-dom-use/target/release/bdu):
```sh
export BDU_SESSION=brief-fixes BDU_CDP=http://127.0.0.1:19222
bdu open 'https://www.apartments.com/condos/houston-tx/'
bdu snapshot --raw > /tmp/brief-fixes-houston-list.raw.json
bdu click 'button "All Filters"'
bdu snapshot --raw > /tmp/brief-fixes-houston.raw.json
bdu open 'https://www.macys.com/shop/handbags-accessories/handbags-wallets?id=203051'
bdu snapshot --raw > /tmp/brief-fixes-macys-grid.raw.json
uv run /tmp/bdu-shot/ev.py brief-fixes 'document.getElementById("filter")?.click()'
bdu settle
bdu snapshot --raw > /tmp/brief-fixes-macys.raw.json
bdu close
```

## First 40 lines, before and after

### Macy's Filter dialog

Before:

```text
url https://www.macys.com/shop/womens/handbags-wallets-accessories/handbags-wallets?id=203051
title "Women's Handbags & Wallets | Macy's"
structure: banner x2, contentinfo x2, dialog, navigation x5, region | lists: 15 (4, 14, 4, 6, 10, 10, 65, 7 items) | forms: 1 (textbox "search input") | headings: 65
e47 document "Women's Handbags & Wallets | Macy's" -> https://www.macys.com/shop/womens/handbags-wallets-accessories/handbags-wallets?id=203051 [focused]
  e239 button "Skip to main content"
  e243 paragraph
    e244 link "Today's Top Deals" -> https://www.macys.com/shop/sale?id=3536
    e247 link "TODAY'S DEALS" -> https://www.macys.com/shop/sale?id=3536
  e248 list
    e122 listitem
      e249 link "Extra 30% off with code FRIEND" -> https://www.macys.com/shop/sale/friends-and-family/Special_offers/Offer%20code%20FRIEND?id=322056
    e123 listitem
      e252 link "15% off beauty gift sets & more" -> https://www.macys.com/shop/sale/by-category/beauty/15-off-beauty?id=286756
    e125 listitem
      e255 link "Up to 75% off clearance" -> https://www.macys.com/shop/sale/clearance-closeout?id=54698
    e127 listitem
      e258 link "Today! $49.99 Free People pullover" -> https://www.macys.com/shop/brands/free-people-clothing/Product_department/Sweaters?id=44498#canvas
  e262 link "See All" -> https://www.macys.com/shop/sale?id=3536
  e264 banner
    e130 link "Macy's Home Page" -> https://www.macys.com/
      e50 image "macys logo" -> https://slimages.macysassets.com/is/content/MacysInc/macys-celebrate-logo-animate-0812-v2?scl=1&qlt=100
    e271 form
      e274 textbox "search input"
    e138 button "Ask Macy's Ask AI"
      e72 image "Ask AI" -> https://assets.macysassets.com/nuxt-app/navigation-wgl/static/public/images/mcom/starIcon.svg
    e15687 link "Sign In" -> https://www.macys.com/account/signin
    e15713 button "Your store" [hasPopup=dialog]
    e141 button "open gift registry drawer" [hasPopup=dialog]
    e55 button "0 item in bag"
    e286 navigation
      e146 list
        e147 listitem
          e287 button "Open Shop All Menu" [hasPopup=menu]
        e149 listitem
          e292 link "Women" -> https://www.macys.com/shop/womens?id=118
          e294 button "Open Women menu"
        e150 listitem
          e295 link "Men" -> https://www.macys.com/shop/mens?id=1
          e297 button "Open Men menu"
        e151 listitem
```

After:

```text
url https://www.macys.com/shop/womens/handbags-wallets-accessories/handbags-wallets?id=203051
title "Women's Handbags & Wallets | Macy's"
structure: dialog "Filter" | banner x2, contentinfo x2, dialog, navigation x5, region | lists: 15 (4, 14, 4, 6, 10, 10, 65, 7 items) | forms: 1 (textbox "search input") | headings: 65

e16298 dialog "Filter"
  e17990 banner
    e17986 heading "Filter"
    e17989 button "close" [focused]
  e18028 button "Get it tomorrow"
  e18038 button "Item Type"
  e18048 button "Brand"
  e18058 button "Price"
  e18068 button "Color"
  e18078 button "Handbag Style"
  e18088 button "Bag & Wallet Material"
  e18098 button "Size"
  e18105 button "See more filters"
  e18115 contentinfo
    e18110 button "Clear" [disabled]
    e18112 button "View 16,548 items"
e47 document "Women's Handbags & Wallets | Macy's" -> https://www.macys.com/shop/womens/handbags-wallets-accessories/handbags-wallets?id=203051 [focused]
  e239 button "Skip to main content"
  e243 paragraph
    e244 link "Today's Top Deals" -> https://www.macys.com/shop/sale?id=3536
    e247 link "TODAY'S DEALS" -> https://www.macys.com/shop/sale?id=3536
  e248 list
    e122 listitem
      e249 link "Extra 30% off with code FRIEND" -> https://www.macys.com/shop/sale/friends-and-family/Special_offers/Offer%20code%20FRIEND?id=322056
    e123 listitem
      e252 link "15% off beauty gift sets & more" -> https://www.macys.com/shop/sale/by-category/beauty/15-off-beauty?id=286756
    e125 listitem
      e255 link "Up to 75% off clearance" -> https://www.macys.com/shop/sale/clearance-closeout?id=54698
    e127 listitem
      e258 link "Today! $49.99 Free People pullover" -> https://www.macys.com/shop/brands/free-people-clothing/Product_department/Sweaters?id=44498#canvas
  e262 link "See All" -> https://www.macys.com/shop/sale?id=3536
  e264 banner
    e130 link "Macy's Home Page" -> https://www.macys.com/
      e50 image "macys logo" -> https://slimages.macysassets.com/is/content/MacysInc/macys-celebrate-logo-animate-0812-v2?scl=1&qlt…
    e271 form
      e274 textbox "search input"
```

### Houston All Filters dialog

Before:

```text
url https://www.apartments.com/condos/houston-tx/
title "Houston TX Condos for Rent - 3,597 Rentals | Apartments.com"
structure: article x3, banner, dialog, navigation x3, region | lists: 3 (43, 8, 2 items) | headings: 14
e96 document "Houston TX Condos for Rent - 3,597 Rentals | Apartments.com" -> https://www.apartments.com/condos/houston-tx/ [focused]
  e1702 banner
    e1703 navigation
      e1705 button " Menu"
      e1726 button " English"
      e1735 link "Apartments.com Logo" -> https://www.apartments.com/
        e109 image "Apartments.com Logo" -> https://www.apartments.com/a/4d9af0/content/images/apartments-for-rent-logo.png
      e654 button "Favorites"
      e1739 button "New Listings"
      e1744 button "Alerts"
      e1749 link "Manage Rentals" -> https://www.apartments.com/rental-manager
      e1750 link "Sign Up" -> javascript:void(0);
      e1752 link "Sign In" -> javascript:void(0);
      e1760 link "Add a Property link" -> https://www.apartments.com/add-property/
  e1772 button "Houston, TX"
  e1777 searchbox "Search"
  e1781 button "Current Location"
  e857 button "Apartments.com Ai "
  e1793 button "Price   " [hasPopup=menu]
  e1800 button "Beds/Baths   " [hasPopup=menu]
  e1807 button "Home Type 1   Clear Home Type filter" [hasPopup=menu]
    e1813 button "Clear Home Type filter"
  e1816 button "Specialty Housing   " [hasPopup=menu]
  e1830 button " All Filters 1" [focused, hasPopup=dialog]
  e1839 button "Save Search "
  e1843 button "Sort " [hasPopup=menu]
  e1866 button "Keyboard shortcuts"
  e897 region "Map"
  e1919 Canvas
  e1921 Canvas
  e1923 Canvas
  e1925 Canvas
  e1927 Canvas
  e1929 Canvas
  e1931 Canvas
  e12393 link "Open this area in Google Maps (opens a new window)" -> https://maps.google.com/maps?ll=29.817631,-95.43155&z=10&t=m&hl=en-US&gl=US&mapclient=apiv3
... 313 more lines (use focus or full)
```

After:

```text
url https://www.apartments.com/condos/houston-tx/
title "Houston TX Condos for Rent - 3,597 Rentals | Apartments.com"
structure: dialog "All Filters 1" | article x3, banner, dialog, navigation x3, region | lists: 3 (43, 8, 2 items) | headings: 14

e15025 dialog "All Filters 1" [modal]
  e15015 button "Close filters"
  e15043 list
    e15038 listitem
      e15037 button "Remove Houston, TX filter"
    e15042 listitem
      e15041 button "Remove Condos filter"
  e15048 textbox "Min Price"
  e15055 textbox "Max Price"
  e15062 paragraph
  e15063 button "Any" [pressed]
  e15064 button "Studio+"
  e15065 button "1+"
  e15066 button "2+"
  e15067 button "3+"
  e15068 button "4+"
  e15072 button "Any" [pressed]
  e15073 button "1+"
  e15074 button "2+"
  e15075 button "3+"
  e15083 button " Apartments"
  e15086 button " Houses"
  e15089 button " Condos" [pressed]
  e15092 button " Townhomes"
  e15098 button " Entire Place"
  e15101 button " Room for Rent"
  e15106 button "Duplex"
  e15108 button "New Construction"
  e15110 button "Fewer than 50 Units"
  e15115 paragraph
  e15117 button "Lifestyle select combobox" [hasPopup=listbox]
  e15147 paragraph
  e15149 button "Short term select combobox" [hasPopup=listbox]
  e15154 paragraph
  e15155 checkbox " Low Income/Income Restricted"
  e15162 button "Pet Policy select combobox" [hasPopup=listbox]
```

### Cars.com results — historical diagnosis fixture

Before:

```text
url https://www.cars.com/shopping/results/?year_max=2015&year_min=2005&makes%5B%5D=bmw&list_price_max=50000&list_price_min=25000&zip=10001&maximum_distance=9999&mileage_max=50000&stock_type=used&sort=list_price&page_size=20&sid=c3e662c0-cd4e-4967-9e4b-8e402129a713
title "Used 2005-2015 BMW for Sale Between $25,000 and $50,000 Nationwide | Cars.com"
structure: banner, contentinfo, main, navigation, region x10 | lists: 18 (4, 7, 29, 3, 9, 7, 4, 8 items) | forms: 2 (textbox "Search in your own words", button "Submit" ; combobox "Search within", MenuListPopup "", option "10 miles", option "20 miles", option "30 miles", option "40 miles") | headings: 49
e43704 document "Used 2005-2015 BMW for Sale Between $25,000 and $50,000 Nationwide | Cars.com" -> https://www.cars.com/shopping/results/?year_max=2015&year_min=2005&makes%5B%5D=bmw&list_price_max=50000&list_price_min=25000&zip=10001&maximum_distance=9999&mileage_max=50000&stock_type=used&sort=list_price&page_size=20&sid=c3e662c0-cd4e-4967-9e4b-8e402129a713 [focused]
  e57099 link "Skip to main content" -> https://www.cars.com/shopping/results/?year_max=2015&year_min=2005&makes%5B%5D=bmw&list_price_max=50000&list_price_min=25000&zip=10001&maximum_distance=9999&mileage_max=50000&stock_type=used&sort=list_price&page_size=20&sid=c3e662c0-cd4e-4967-9e4b-8e402129a713#main-content
  e57103 banner
    e57105 navigation "primary"
      e57111 link "Cars.com" -> https://www.cars.com/
        e43797 image "Cars.com" -> https://www.cars.com/images/cars_logo_primary@2x-53820ca3431bcb460d83320fcd9e12f2.png?vsn=d
      e57112 list
        e57113 listitem
          e57114 link "Buy" -> https://www.cars.com/shopping/
          e57115 button "Buy menu"
        e57119 listitem
          e57120 link "Sell" -> https://www.cars.com/sell/
          e57121 button "Sell menu"
        e57125 listitem
          e57126 link "Research" -> https://www.cars.com/research/
          e57127 button "Research menu"
        e57131 listitem
          e57132 link "Finance" -> https://www.cars.com/finance/
          e57133 button "Finance menu"
      e48372 button "Account" [hasPopup=dialog]
  e57514 main
    e57519 sectionheader
      e57520 heading "Used 2005-2015 BMW for sale between $25,000 and $50,000 nationwide"
    e57521 region "Applied filters and sort"
      e49970 button "Previous" [disabled]
      e49973 button "Next" [disabled]
      e44322 list
        e44307 listitem
          e50122 button "Used Remove filter"
            e51552 image "Remove filter"
              e57528 image
        e44309 listitem
          e50125 button "BMW Remove filter"
            e51553 image "Remove filter"
              e57530 image
        e44311 listitem
          e50128 button "2005 or newer Remove filter"
```

After:

```text
url https://www.cars.com/shopping/results/?year_max=2015&year_min=2005&makes%5B%5D=bmw&list_price_max=5…
title "Used 2005-2015 BMW for Sale Between $25,000 and $50,000 Nationwide | Cars.com"
structure: banner, contentinfo, main, navigation, region x10 | lists: 18 (4, 7, 29, 3, 9, 7, 4, 8 items) | forms: 2 (textbox "Search in your own words", button "Submit" ; combobox "Search within", MenuListPopup "", option "10 miles", option "20 miles", option "30 miles", option "40 miles") | headings: 49

e57514 main
  e57519 sectionheader
    e57520 heading "Used 2005-2015 BMW for sale between $25,000 and $50,000 nationwide"
  e57521 region "Applied filters and sort"
    e49970 button "Previous" [disabled]
    e49973 button "Next" [disabled]
    e44322 list
      e44307 listitem
        e50122 button "Used Remove filter"
          e51552 image "Remove filter"
      e44309 listitem
        e50125 button "BMW Remove filter"
          e51553 image "Remove filter"
      e44311 listitem
        e50128 button "2005 or newer Remove filter"
          e51554 image "Remove filter"
      e44313 listitem
        e50131 button "2015 or older Remove filter"
          e51555 image "Remove filter"
      e44315 listitem
        e50134 button "From $25K Remove filter"
          e51556 image "Remove filter"
      e44317 listitem
        e50137 button "Up to $50K Remove filter"
          e51557 image "Remove filter"
      e44319 listitem
        e50140 button "Below 50K mi. Remove filter"
          e51558 image "Remove filter"
    e50815 combobox "Lowest price" = "Sort: Lowest price" [hasPopup=listbox]
  e57563 region "Filters"
    e57564 link "Skip to Listings" -> https://www.cars.com/shopping/results/?year_max=2015&year_min=2005&makes%5B%5D=bmw&list_price_max=5…
    e44896 status
    e48425 button "Clear all filters"
    e49219 button "Savesearch"
    e44880 form
      e44886 textbox "Search in your own words"
```

## Verification

These passed after committing and pushing the implementation:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
git diff 11ac486 --check
```

Release tests: 197 passed; four existing opt-in tests ignored (live actionability, MCP smoke, APC parity, corpus-report regeneration). No additional OMW task was run.

## Three live tasks

Exactly one run of each requested task, using this worktree's target/release/bdu, Sonnet 5.5, registry disabled, and session brief-fixes. The harness already supported --tasks; no harness change was necessary.

Commands:
```sh
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_SESSION=brief-fixes BDU_CDP=http://127.0.0.1:19222 uv run bench/harness.py --arms bdu --repeats 1 --tasks-file bench/omw-tasks.json --tasks 636b07af4dd97c1793733db1fd1b90b8,367d843c640637745e8fafa741cca13b,fcf4952d2a1d80ea505c555c3c3b54e7 --timeout 300 --results bench/results/omw-brief-fixes.jsonl
uv run bench/judge.py bench/results/omw-brief-fixes.jsonl
BDU_SESSION=brief-fixes BDU_CDP=http://127.0.0.1:19222 target/release/bdu close
```

Results: [raw run records](../../bench/results/omw-brief-fixes.jsonl), [judged records](../../bench/results/omw-brief-fixes.judged.jsonl).

The harness's legacy success field is null because these OMW tasks have no exact expected-answer strings. Executor completion is reported separately from the two text judges. These are conservative action-history/final-answer text judges, not the official screenshot-based WebJudge.

| Task | Executor completed | Calls | Seconds | Coordinate deopts | Judge A | Judge B |
| --- | --- | ---: | ---: | ---: | --- | --- |

| 636b07af | False | 12 | 71.96 | 4 | False (ineligible) | False (ineligible) |
| 367d843c | True | 8 | 40.64 | 0 | False (graded) | False (graded) |
| fcf4952d | True | 7 | 34.50 | 4 | False (graded) | False (graded) |


- Macy's 636b07af: no final answer after 12 calls. Calls 4, 7, 9, and 10 failed with DOM.getNodeForLocation while clicking Color. Both judges marked the incomplete run ineligible. The dialog capture demonstrates improved visibility but does not establish live completion.
- Houston 367d843c: executor completed in eight calls, returning 12905 Woodforest Blvd Unit 705 ($1,200, 1,010 sq ft) and a claimed 2,375 filtered results. Its programs fill Max Price, choose minimum square feet, pick December 1, and read results. No BLOCKED header or coordinate deopt occurred. Both judges failed because the action-history/final-answer evidence did not verify applied filters or the unit's December 1 availability; the answer explicitly said the listing had not been opened to confirm availability. Call 4 also attempted an unsupported screenshot statement; it recovered on subsequent calls.
- Cars.com fcf4952d: the run reached real results despite the earlier capture challenge. It targeted Cylinders immediately after navigating, rather than guessing Engine. Calls 2, 3, 4, and 6 failed with DOM.getNodeForLocation, so the 8-cylinder filter was never applied. It ultimately returned an unfiltered Listings region dump, which still passed executor answer validation. This is a remaining validation limitation: the requested label/control-dump rules do not catch prose-like listing dumps. Both judges failed it.

All eight coordinate deopts contain DOM.getNodeForLocation; none contain intercepted. Fixing those clicks remains outside this branch. No live run was classified as site-blocked.

The harness closed each task session without cleanup errors. An additional close succeeded after the run; the brief-fixes session file no longer existed. Unrelated user tabs were left alone. The harness's incidental overwrites of legacy per-task result copies were restored; only the requested aggregate run/judge files are committed.

## Remaining limits

No judge-verified task completion is claimed (0/3 pass both judges). Coordinate handling, lazy-dialog settling, per-listing availability verification, and rejection of prose-like listing dumps remain unresolved. The new tests verify the requested brief, hint, block, label/control-dump, popup-role, and recycled-ref behavior independently of those live task failures.
