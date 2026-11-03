import json
rows = []
args = json.loads('["2026-11-08T00:00:00.000Z", ["campsite_type_of_use:Overnight", "campsite_type_of_use:na", "entity_type:campground"], false, false, false, 38.0321, -78.489, "Charlottesville, Virginia", 2000, 10, "available", 0, "2026-11-06T00:00:00.000Z"]')
rows.append(site.search_results_2(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10], args[11], args[12]))
done(json.dumps(rows))
