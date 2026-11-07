navigate('{{base}}/playwright_actionability/select_by_value.html')
select('combobox Country', 'CA')
assert js('target.value')=='CA'
done(read('paragraph'))
