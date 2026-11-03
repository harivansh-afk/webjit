import json
rows = []
args = json.loads('[true, "38.900372,-77.263649", "Opt"]')
rows.append(site.search_what(args[0], args[1], args[2]))
done(json.dumps(rows))
