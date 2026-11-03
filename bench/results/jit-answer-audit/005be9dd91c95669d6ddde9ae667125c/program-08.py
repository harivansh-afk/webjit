import json
rows = []
args = json.loads('["CHARLOTTESVILLE", "US", ""]')
rows.append(site.detail_offices_details(args[0], args[1], args[2]))
done(json.dumps(rows))
