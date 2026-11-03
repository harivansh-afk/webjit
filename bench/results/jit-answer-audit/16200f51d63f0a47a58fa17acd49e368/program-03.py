import json
rows = []
args = json.loads('["search.trending_keywords", 1, "search_top"]')
rows.append(site.search_titles(args[0], args[1], args[2]))
done(json.dumps(rows))
