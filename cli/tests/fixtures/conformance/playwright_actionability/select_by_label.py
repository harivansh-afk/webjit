navigate('{{base}}/playwright_actionability/select_by_label.html')
select('combobox Country', 'Canada')
assert js('target.value')=='CA'
done(read('paragraph'))
