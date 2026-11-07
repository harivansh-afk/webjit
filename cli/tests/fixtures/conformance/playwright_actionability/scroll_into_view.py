navigate('{{base}}/playwright_actionability/scroll_into_view.html')
assert js('scrollX===0 && scrollY===0')
click('button Far away')
done(read('paragraph'))
