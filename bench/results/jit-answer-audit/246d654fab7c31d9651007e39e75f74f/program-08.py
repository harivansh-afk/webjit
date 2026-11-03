import json
rows = []
args = json.loads('["parent_asset_id:233415", 500]')
rows.append(site.list_amenities(args[0], args[1]))
done(json.dumps(rows))
