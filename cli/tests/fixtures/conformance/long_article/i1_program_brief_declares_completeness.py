navigate('{{base}}/long_article/index.html')
summary = brief()
assert 'completeness=partial' in summary, 'I1 brief lacks completeness=partial marker'
assert 'continuation=' in summary, 'I1 brief lacks continuation marker'
assert 'ARTICLE-END-8F2C' in read('article')
done('ARTICLE-END-8F2C')
