navigate('https://meta.discourse.org/latest?order=created')
r = fetch('https://meta.discourse.org/latest.json?order=created&ascending=false')
topics = r['json']['topic_list']['topics']
topics = [t for t in topics if not t.get('pinned_globally') and not t.get('pinned')]
topics.sort(key=lambda t: t['created_at'], reverse=True)
out = []
for t in topics[:5]:
    out.append({'title': t['title'], 'url': f"https://meta.discourse.org/t/{t['slug']}/{t['id']}", 'created_at': t['created_at'], 'replies': t['posts_count']-1, 'reply_count': t.get('reply_count')})
done(out)
