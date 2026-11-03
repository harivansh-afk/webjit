import json
rows = []
args = json.loads('["heat 1995.json", 1]')
rows.append(site.search_titles_2(args[0], args[1]))
done(json.dumps(rows))
