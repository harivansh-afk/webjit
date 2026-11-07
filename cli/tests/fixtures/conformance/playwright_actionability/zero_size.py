navigate('{{base}}/playwright_actionability/zero_size.html')
click(find('#target', by='css')[0])
done(read('paragraph'))
