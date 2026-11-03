import json
rows = []
args = json.loads('["6613463,6613505,6613456,6613450,6613490,13085295,10786954,6613458,10904885"]')
rows.append(site.search_products(args[0]))
done(json.dumps(rows))
