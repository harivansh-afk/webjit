import json
rows = []
args = json.loads('[{"adParameters": {"userAgent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36", "pageType": "search", "subPageType": "main"}, "displayAdTargetingParameters": {"adLayout": "desktop_standard"}, "webAdTargetingParameters": {"site": "CONSUMER", "url": "https://www.imdb.com/find/?q=Heat%201995&ref_=hm_nv_srb_sm", "referrer": "https://www.imdb.com/", "slotSizeMap": [{"name": "inlinebottom", "width": 970, "height": 250}, {"name": "inline20", "width": 970, "height": 250}, {"name": "adhesion_bottom", "width": 728, "height": 90}, {"name": "inline40", "width": 300, "height": 250}]}}]')
rows.append(site.other_creative_info(args[0]))
done(json.dumps(rows))
