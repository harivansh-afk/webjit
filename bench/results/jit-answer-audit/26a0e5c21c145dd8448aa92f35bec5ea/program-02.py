import json
rows = []
args = json.loads('["provider", "PS609", "PS609", false, "Optometrist", true, false, false, "", 1, "39.961960,-83.002983", "R5177ec6b4b55c76dae", "PracticingSpecialty", "S96e3", "bestmatch", "18:06", "Optometrist", "Columbus, OH"]')
rows.append(site.search_usearch(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10], args[11], args[12], args[13], args[14], args[15], args[16], args[17]))
done(json.dumps(rows))
