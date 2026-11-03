import json
rows = []
args = json.loads('[701]')
rows.append(site.detail_stations(args[0]))
done(json.dumps(rows))
