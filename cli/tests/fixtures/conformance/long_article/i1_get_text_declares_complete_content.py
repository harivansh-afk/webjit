navigate('{{base}}/long_article/index.html')
text = read('article')
assert 'ARTICLE-END-8F2C' in text
done('ARTICLE-END-8F2C')
