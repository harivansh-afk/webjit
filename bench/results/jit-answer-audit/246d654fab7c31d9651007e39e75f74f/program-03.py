import json
rows = []
args = json.loads('["asset_id:233415", true, 1000, 0]')
rows.append(site.search_campsites(args[0], args[1], args[2], args[3]))
done(json.dumps(rows))
