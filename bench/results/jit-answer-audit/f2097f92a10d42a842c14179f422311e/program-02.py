import json
rows = []
args = json.loads('["pcat17071", "Samsung 8K TV"]')
rows.append(site.search_searchpage_jsp(args[0], args[1]))
done(json.dumps(rows))
