navigate('{{base}}/playwright_actionability/display_none.html')
click(find('#target', by='css')[0])
done(read('paragraph'))
