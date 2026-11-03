import json
rows = []
args = json.loads('["Alley Spring"]')
rows.append(site.search_campgrounds(args[0]))
done(json.dumps(rows))
