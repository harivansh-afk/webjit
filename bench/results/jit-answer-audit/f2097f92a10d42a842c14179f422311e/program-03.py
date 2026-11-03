import json
rows = []
args = json.loads('["l", "en-US"]')
rows.append(site.other_price_change_notification(args[0], args[1]))
done(json.dumps(rows))
