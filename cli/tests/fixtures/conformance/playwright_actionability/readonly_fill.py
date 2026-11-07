navigate('{{base}}/playwright_actionability/readonly_fill.html')
fill('textbox Message', 'replacement')
done(read('paragraph'))
