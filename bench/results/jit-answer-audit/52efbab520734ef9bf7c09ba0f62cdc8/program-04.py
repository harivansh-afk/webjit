import json
rows = []
args = json.loads('["Alpine Ridge"]')
rows.append(site.search_campgrounds(args[0]))
args = json.loads('[233415]')
rows.append(site.detail_campgrounds(args[0]))
done(json.dumps(rows))
