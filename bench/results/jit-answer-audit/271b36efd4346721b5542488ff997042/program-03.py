import json
rows = []
args = json.loads('["6614313,6689812,6691506,6691841,6677993,6691853,12945540,12945437,6428324"]')
rows.append(site.search_products(args[0]))
done(json.dumps(rows))
