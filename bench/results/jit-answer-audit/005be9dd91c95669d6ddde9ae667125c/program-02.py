import json
rows = []
args = json.loads('[]')
rows.append(site.detail_allowance())
done(json.dumps(rows))
