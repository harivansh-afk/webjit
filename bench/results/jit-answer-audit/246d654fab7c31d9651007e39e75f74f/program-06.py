import json
rows = []
args = json.loads('["type", "asset_id:233415", 0]')
rows.append(site.search_campsites_2(args[0], args[1], args[2]))
done(json.dumps(rows))
