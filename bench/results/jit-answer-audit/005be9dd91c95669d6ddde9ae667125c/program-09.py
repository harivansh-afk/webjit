import json
rows = []
args = json.loads('["sitemap.html"]')
rows.append(site.detail_content(args[0]))
done(json.dumps(rows))
