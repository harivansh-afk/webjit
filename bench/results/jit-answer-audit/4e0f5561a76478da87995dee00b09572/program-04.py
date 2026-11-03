import json
rows = []
args = json.loads('[10021, 349727, "locality"]')
rows.append(site.detail_weather_forecast(args[0], args[1], args[2]))
done(json.dumps(rows))
