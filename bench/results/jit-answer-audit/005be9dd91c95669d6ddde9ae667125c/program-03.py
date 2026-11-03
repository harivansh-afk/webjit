import json
rows = []
args = json.loads('[]')
rows.append(site.list_emergency())
done(json.dumps(rows))
