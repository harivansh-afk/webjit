import json
rows = []
args = json.loads('[true, "39.961960,-83.002983", "Optometrist"]')
rows.append(site.search_what(args[0], args[1], args[2]))
done(json.dumps(rows))
