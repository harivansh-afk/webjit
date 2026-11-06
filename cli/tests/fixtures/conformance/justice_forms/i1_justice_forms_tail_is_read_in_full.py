navigate('{{base}}/justice_forms/index.html')
text = read('main')
assert 'Annuity Broker Declaration' in text
assert 'Uranium Mill Employee Claim Form' in text
done('Annuity Broker Declaration; Uranium Mill Employee Claim Form')
