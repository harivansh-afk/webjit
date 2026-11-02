navigate('data:text/html,%3C%21doctype%20html%3E%3Ctitle%3EPython%20smoke%3C/title%3E%3Cmain%3E%3Ch1%3EPython%20programs%3C/h1%3E%3Clabel%3EName%3Cinput%20aria-label%3D%22Name%22%3E%3C/label%3E%3Clabel%3EKind%3Cselect%20aria-label%3D%22Kind%22%3E%3Coption%20value%3D%22one%22%3EOne%3C/option%3E%3Coption%20value%3D%22two%22%3ETwo%3C/option%3E%3C/select%3E%3C/label%3E%3Cbutton%20onclick%3D%22document.getElementById%28%27message%27%29.textContent%3D%27Saved%20%27%2Bdocument.querySelector%28%27input%27%29.value%22%3ESave%3C/button%3E%3Cp%20id%3D%22message%22%3EReady%3C/p%3E%3Ca%20href%3D%22https%3A//example.com%22%3EExample%3C/a%3E%3C/main%3E')
expect_url('data:*')
expect_text('Ready')
fill('textbox "Name"', 'Monty')
select('combobox "Kind"', 'two')
key('Tab')
scroll(100)
click('button "Save"')
expect_text('Saved Monty')
expect('button "Save"')
expect_text('Ready', present=False)
expect('button "Missing"', present=False)
assert read_re('Saved (Monty)') == 'Monty'
assert read_all('heading') == ['Python programs']
assert 'Saved Monty' in read('main')
assert 'Python' in brief()
rows = read_lines('main')
links = []
for row in rows:
    if row['role'] == 'link' and row['href']:
        links.append(f"{row['name']}: {row['href']}")
done('Smoke passed; ' + '\n'.join(links))
