navigate('{{base}}/empty_results/index.html')
expect('listitem', present=False)
assert not exists('listitem')
done('0 results')
