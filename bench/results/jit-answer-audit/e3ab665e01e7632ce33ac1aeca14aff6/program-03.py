import json
rows = []
args = json.loads('["Alley Creek Camp"]')
rows.append(site.search_campgrounds(args[0]))
done(json.dumps(rows))
