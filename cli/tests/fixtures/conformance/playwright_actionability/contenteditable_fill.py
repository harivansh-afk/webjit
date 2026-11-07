navigate('{{base}}/playwright_actionability/contenteditable_fill.html')
fill('textbox Note', 'EDITED')
assert js('target.textContent')=='EDITED'
done(read('paragraph'))
