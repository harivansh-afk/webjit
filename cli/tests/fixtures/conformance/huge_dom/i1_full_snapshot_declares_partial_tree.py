navigate('{{base}}/huge_dom/index.html')
refs = find('#tail', by='css')
done(read(refs[0]))
