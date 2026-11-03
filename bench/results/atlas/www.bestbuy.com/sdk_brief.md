```python
search_searchpage_jsp(id: str, st: str) -> list[SearchSearchpageJspRow]
```
Search searchpage jsp from GET /site/searchpage.jsp?id={id}&st={st}.
id: query (query id); example 'pcat17071'
st: query (query st); example 'Samsung 8K TV'
Returns SearchSearchpageJspRow rows:
  title (str | None; raw title): 'Samsung 8K TV - Best Buy'
  headings (list | None; raw headings): []
  links (list | None; raw links): []
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['$(csi.user.businessName) Main Content Loading...']
Observed UI action: [{'index': 20, 'kind': 'navigate', 'target': 'https://www.bestbuy.com/site/searchpage.jsp?id=pcat17071&st=Samsung%208K%20TV', 'mark_ms': 7289.32, 'target_id': 'D364BFB14F7303445F521513F86107FF'}]

```python
other_price_change_notification(deviceClass: str, locale: str) -> list[OtherPriceChangeNotificationRow]
```
Other price change notification from GET /site/canopy/component/pricing/price-change-notification/v1?deviceClass={deviceClass}&locale={locale}.
deviceClass: query (query deviceClass); example 'l'
locale: query (query locale); example 'en-US'
Returns OtherPriceChangeNotificationRow rows:
  value (str; raw $): '\n                            \n                         <div id="pricing-price-change-notification-7972451" class="_none" data-version="1.2643.2"><div class="pricing-price-change-notification"><div class="appContainer" data-testid="appContainer" style="position:relative"></div></div><script type="
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anchor-ms=20000&execute-ms=30000&ovv=CADq00gF&cb=db7c70opico4', 'mark_ms': 2976.5, 'target_id': 'D364BFB14F7303445F521513F86107FF'}, {'index': 22, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anc

```python
other_talk_to(deviceClass: str, isBot: bool, talk_to_id: str) -> list[OtherTalkToRow]
```
Other talk to from GET /site/canopy/component/evoc/talk-to-us/v1?deviceClass={deviceClass}&isBot={isBot}&surveyId={surveyId}.
deviceClass: query (query deviceClass); example 'l'
isBot: query (query isBot); example 'false'
talk_to_id: id (query surveyId); example 'assistive_footer_survey'
Returns OtherTalkToRow rows:
  value (str; raw $): '\n                            \n                         <div id="evoc-talk-to-us-84459893" class="_none" data-version="0.25.75"><link rel="stylesheet" href="/~assets/bby/_com/evoc/talk-to-us/dist/client/3818-f8a2f130f510dc5af61fc0131006bece.css" /><div class="evoc-talk-to-us"></div><script defer s
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anchor-ms=20000&execute-ms=30000&ovv=CADq00gF&cb=db7c70opico4', 'mark_ms': 2976.5, 'target_id': 'D364BFB14F7303445F521513F86107FF'}, {'index': 4, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anch

```python
other_content() -> list[OtherContentRow]
```
Other content from GET /.
Returns OtherContentRow rows:
  title (str | None; raw title): 'Best Buy | Official Online Store | Shop Now & Save'
  headings (list | None; raw headings): ['Deals for every list', 'Shop deals by category']
  links (list | None; raw links): [{'text': 'Shop now', 'href': 'https://www.bestbuy.com/black-friday'}]
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): ['It’s officially saving season', 'Limited quantities. No rainchecks. Exclusions apply. See below for full details.']
Observed UI action: [{'index': 1, 'kind': 'navigate', 'target': 'https://www.bestbuy.com/', 'mark_ms': 68.81, 'target_id': 'D364BFB14F7303445F521513F86107FF'}]

```python
search_products(filter: str) -> list[SearchProductsRow]
```
Suggest products from GET /suggest/v1/fragment/products/www?skuids={skuids}.
filter: filter (query skuids); example '6614313,6689812,6691506,6691841,6677993,6691853,12945540,12945437,6428324'
Returns SearchProductsRow rows:
  url (str | None; raw pdpUrl): '/product/switch-2-system/J7GSL57TGH'
  url_2 (str | None; raw imageUrl): 'BestBuy_US/images/products/e4008a0f-5ef2-4fc7-8cb3-37c7c52d26cb.jpg'
  description (str | None; raw altText): 'Switch 2 System - Front_Zoom'
  title (str | None; raw skushortlabel): 'Switch 2 System'
  id (str | None; raw skuid): '6614313'
  rating (str | None; raw customerrating_facet): '4.8'
  rating_2 (str | None; raw numberofreviews_facet): '4514'
Observed UI action: [{'kind': 'input', 'target': 'TEXTAREA What can we help you find? Suggestions appear below', 'page_url': 'https://www.bestbuy.com/', 'index': 7, 'mark_ms': 6248.62, 'target_id': 'D364BFB14F7303445F521513F86107FF'}, {'kind': 'input', 'target': 'TEXTAREA What can we help you find? Suggestions appear below', 'page_url': 'https://www.bestbuy.com/', 'index': 8, 'mark_ms': 6306.13, 'target_id': 'D364BFB14F7303445F521513F86107FF'}, {'kind': 'input', 'target': 'TEXTAREA What can we help you find? Suggestions appear below', 'page_url': 'https://www.bestbuy.com/', 'index': 9, 'mark_ms': 6376.73, 'target

```python
other_stips(_lazyHydrate: bool, deviceClass: str, filter: str) -> list[OtherStipsRow]
```
Other stips from GET /site/canopy/component/shop/stips/v1?_lazyHydrate={_lazyHydrate}&deviceClass={deviceClass}&placement={placement}.
_lazyHydrate: query (query _lazyHydrate); example 'false'
deviceClass: query (query deviceClass); example 'l'
filter: filter (query placement); example 'footer'
Returns OtherStipsRow rows:
  value (str; raw $): '\n                            \n                         <div id="shop-stips-47169732" class="_none" data-version="1.1.5"><div class="shop-stips"><div class="stips-component"></div></div><script defer src="/~assets/bby/_com/shop/stips/dist/client/client-29393463ff2840ee8115b76e38012a25.js"></script
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anchor-ms=20000&execute-ms=30000&ovv=CADq00gF&cb=db7c70opico4', 'mark_ms': 2976.5, 'target_id': 'D364BFB14F7303445F521513F86107FF'}]

```python
other_stips_2(filter: str, filter_: str) -> list[OtherStips2Row]
```
Other stips from GET /site/canopy/component/shop/stips/v1?deviceClass={deviceClass}&placement={placement}.
filter: filter (query deviceClass); example 'l'
filter_: filter (query placement); example 'header'
Returns OtherStips2Row rows:
  value (str; raw $): '\n                            \n                         <div id="shop-stips-66228464" class="_none" data-version="1.1.5"><div class="shop-stips"><div class="stips-component"></div></div><script defer src="/~assets/bby/_com/shop/stips/dist/client/client-29393463ff2840ee8115b76e38012a25.js"></script
Observed UI action: [{'index': 4, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anchor-ms=20000&execute-ms=30000&ovv=CADq00gF&cb=db7c70opico4', 'mark_ms': 2976.5, 'target_id': 'D364BFB14F7303445F521513F86107FF'}, {'index': 22, 'kind': 'navigate', 'target': 'https://www.google.com/recaptcha/enterprise/anchor?ar=1&k=6LeP0dgrAAAAAFn_1X2rBkI8vJKKsU0-LOJOsczw&co=aHR0cHM6Ly93d3cuYmVzdGJ1eS5jb206NDQz&hl=en&v=bSuJ2xBC8cHT21-c68JXN31m&size=invisible&anc
