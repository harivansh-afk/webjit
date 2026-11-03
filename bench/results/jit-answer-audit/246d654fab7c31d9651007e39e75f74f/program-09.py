import json
rows = []
args = json.loads('[233415, "Campground"]')
rows.append(site.other_aggregate(args[0], args[1]))
done(json.dumps(rows))
