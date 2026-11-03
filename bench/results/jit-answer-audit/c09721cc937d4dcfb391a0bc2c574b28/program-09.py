import json
rows = []
args = json.loads('[233415]')
rows.append(site.detail_asset(args[0]))
done(json.dumps(rows))
