navigate('{{base}}/playwright_actionability/visibility_hidden.html')
click(find('#target', by='css')[0])
done(read('paragraph'))
