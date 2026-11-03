import json
rows = []
args = json.loads('[]')
rows.append(site.list_accuweather())
done(json.dumps(rows))
