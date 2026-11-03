import json
rows = []
args = json.loads('["6f22b6f9-9643-47d7-94a7-853ecff8bb11"]')
rows.append(site.detail_rating(args[0]))
done(json.dumps(rows))
