navigate('{{base}}/huge_dom/index.html')
refs = find('#tail', by='css')
assert len(refs) == 1
done(read(refs[0]))
