import json
rows = []
args = json.loads('[]')
rows.append(site.list_fetch_faqs_topfaqs_kbase_qrdigitalfaqs())
done(json.dumps(rows))
