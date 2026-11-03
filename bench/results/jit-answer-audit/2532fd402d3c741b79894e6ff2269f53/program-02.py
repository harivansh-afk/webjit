import json
rows = []
args = json.loads('[true, "HOME_PAGE_SEARCH", 102906937284094959, 594583553105223681, 594583572254040065, 10203]')
rows.append(site.search_instant_results(args[0], args[1], args[2], args[3], args[4], args[5]))
done(json.dumps(rows))
