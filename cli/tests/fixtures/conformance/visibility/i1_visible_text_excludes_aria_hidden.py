navigate('{{base}}/visibility/index.html')
text = read('main')
assert 'HIDDEN-CODE-99' not in text
assert 'DISPLAY-NONE-84' not in text
done(text)
