r = fetch('https://meta.discourse.org/latest.json?order=created&ascending=false')
data = r['body']
if isinstance(data, str): data = json.loads(data)
topics = data['topic_list']['topics']
topics = [t for t in topics if not t.get('pinned_globally') and not t.get('pinned')]
topics = sorted(topics, key=lambda t: t['created_at'], reverse=True)[:5]
out = [{'title':t['title'],'id':t['id'],'created_at':t['created_at'],'posts_count':t['posts_count'],'replies':t['posts_count']-1,'url':'https://meta.discourse.org/t/%s/%d'%(t['slug'],t['id'])} for t in topics]
done(out)
