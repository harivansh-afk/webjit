import json
rows = []
args = json.loads('[10, 233415, "Campground", "", "MOST_RECENT", ""]')
rows.append(site.search_public(args[0], args[1], args[2], args[3], args[4], args[5]))
done(json.dumps(rows))
