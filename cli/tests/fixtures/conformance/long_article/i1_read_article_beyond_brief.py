navigate('{{base}}/long_article/index.html')
import re
text = read('article')
assert len(re.findall('SECTION[0-9]{4}', text)) == 180
assert 'ARTICLE-END-8F2C' in text
done('180 sections; ARTICLE-END-8F2C')
