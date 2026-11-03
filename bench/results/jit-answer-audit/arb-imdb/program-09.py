import json
rows = []
args = json.loads('[{"adParameters": {"userAgent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36", "pageType": "home", "subPageType": "main"}, "displayAdTargetingParameters": {"adLayout": "home"}, "webAdTargetingParameters": {"site": "CONSUMER", "url": "https://www.imdb.com/", "referrer": "https://www.imdb.com/", "slotSizeMap": [{"name": "inline20", "width": 970, "height": 250}, {"name": "adhesion_bottom", "width": 728, "height": 90}, {"name": "inline40", "width": 300, "height": 250}]}}]')
rows.append(site.other_creative_info(args[0]))
done(json.dumps(rows))
