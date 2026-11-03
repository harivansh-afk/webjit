import json
rows = []
args = json.loads('[233415, "2026-11-01T00:00:00.000Z"]')
rows.append(site.detail_campground(args[0], args[1]))
done(json.dumps(rows))
