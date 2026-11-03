import json
rows = []
args = json.loads('[]')
rows.append(site.detail_wiki())
done(json.dumps(rows))
