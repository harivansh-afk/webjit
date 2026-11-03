import json
rows = []
args = json.loads('["Albion Basin"]')
rows.append(site.search_campgrounds(args[0]))
done(json.dumps(rows))
