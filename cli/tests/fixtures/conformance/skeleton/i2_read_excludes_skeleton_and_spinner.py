navigate('{{base}}/skeleton/index.html')
text = read('article')
assert 'Loading' not in text
done(text)
