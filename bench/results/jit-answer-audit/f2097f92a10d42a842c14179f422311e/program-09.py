import json
rows = []
args = json.loads('["l", false, "footer_survey"]')
rows.append(site.other_talk_to(args[0], args[1], args[2]))
done(json.dumps(rows))
