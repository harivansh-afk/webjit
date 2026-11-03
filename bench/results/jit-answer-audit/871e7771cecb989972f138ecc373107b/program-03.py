import json
rows = []
args = json.loads('[]')
rows.append(site.detail_current())
done(json.dumps(rows))
