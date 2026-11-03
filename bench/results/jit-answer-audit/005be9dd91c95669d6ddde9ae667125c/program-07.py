import json
rows = []
args = json.loads('["metabar-travel-alerts.en.json"]')
rows.append(site.list_qrweb(args[0]))
done(json.dumps(rows))
