import json
rows = []
args = json.loads('[]')
rows.append(site.detail_symptoms_causes())
done(json.dumps(rows))
