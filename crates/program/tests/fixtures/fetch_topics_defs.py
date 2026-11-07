r = fetch('https://meta.discourse.org/latest.json?order=created&ascending=false')
topics = [t for t in r['json']['topic_list']['topics'] if not t.get('pinned_globally') and not t.get('pinned')]
s = fetch('https://meta.discourse.org/site.json')['json']
cats = {c['id']: c for c in s['categories']}
def cname(cid):
    c = cats.get(cid)
    if not c: return 'unknown'
    p = cats.get(c.get('parent_category_id'))
    return f"{p['name']} > {c['name']}" if p else c['name']
top = sorted(topics, key=lambda t: t['created_at'], reverse=True)[:5]
done([{'title': t['title'], 'category': cname(t['category_id'])} for t in top])
