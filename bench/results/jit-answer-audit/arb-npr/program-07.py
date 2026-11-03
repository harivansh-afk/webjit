import json
rows = []
args = json.loads('[]')
rows.append(site.search_recommendations())
done(json.dumps(rows))
