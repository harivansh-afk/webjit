navigate('{{base}}/playwright_actionability/covered_fill.html')
fill('textbox Message', 'FILLED')
assert state('textbox Message')['value']=='FILLED'
done(read('paragraph'))
