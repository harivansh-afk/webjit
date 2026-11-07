navigate('{{base}}/playwright_actionability/aria_readonly_fill.html')
fill('textbox Message', 'replacement')
done(read('paragraph'))
