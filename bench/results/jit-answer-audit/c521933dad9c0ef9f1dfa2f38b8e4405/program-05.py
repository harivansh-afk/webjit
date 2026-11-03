import json
rows = []
args = json.loads('["en-us", 331243, false]')
rows.append(site.detail_current_conditions(args[0], args[1], args[2]))
done(json.dumps(rows))
