import json
rows = []
args = json.loads('[]')
rows.append(site.detail_giving())
done(json.dumps(rows))
