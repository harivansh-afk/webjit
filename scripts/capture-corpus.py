import json, os, subprocess
from pathlib import Path
pages = [
('hn-front','https://news.ycombinator.com/'),('hn-comments','https://news.ycombinator.com/item?id=8863'),
('wiki-linux','https://en.wikipedia.org/wiki/Linux'),('wiki-short','https://en.wikipedia.org/wiki/Hello_world'),
('mdn-flatmap','https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/flatMap'),
('docsrs-serde','https://docs.rs/serde/latest/serde/'),('pypi-httpx','https://pypi.org/project/httpx/'),
('github-repo','https://github.com/rust-lang/rust'),('github-issues','https://github.com/rust-lang/rust/issues'),('github-issue','https://github.com/rust-lang/rust/issues/1'),
('duckduckgo','https://duckduckgo.com/?q=rust'),
*[(f'internet-{p.replace("/","-")}',f'https://the-internet.herokuapp.com/{p}') for p in ['login','dropdown','checkboxes','tables','dynamic_loading/2','inputs','iframe']],
('books-list','https://books.toscrape.com/'),('books-product','https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html'),
('crates-search','https://crates.io/search?q=serde'),('wiki-long','https://en.wikipedia.org/wiki/History_of_computing'),
('bbc','https://www.bbc.com/'),('apnews','https://apnews.com/'),('usa-gov','https://www.usa.gov/'),
('example','https://example.com/'),('rust-book','https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html'),
('w3c-tables','https://www.w3.org/WAI/tutorials/tables/'),('httpbin-forms','https://httpbin.org/forms/post'),
('internet-nested-frames','https://the-internet.herokuapp.com/nested_frames'),('internet-status','https://the-internet.herokuapp.com/status_codes'),
('quotes','https://quotes.toscrape.com/'),('python-docs','https://docs.python.org/3/library/itertools.html'),
]
env = dict(os.environ, WEBJIT_SESSION='corpus')
bin = 'target/release/webjit'
results=[]
try:
 for slug,url in pages:
  entry={'slug':slug,'url':url}
  try:
   opened=subprocess.run([bin,'--background','open',url],env=env,capture_output=True,text=True,timeout=75)
   if opened.returncode: raise RuntimeError(opened.stderr.strip())
   snap=subprocess.run([bin,'--background','snapshot','--raw'],env=env,capture_output=True,timeout=45)
   if snap.returncode: raise RuntimeError(snap.stderr.decode())
   raw=json.loads(snap.stdout)
   title=raw.get('title','') or ''
   nodes=raw['ax']['nodes']
   if len(snap.stdout)>8_000_000: raise RuntimeError('raw fixture exceeds 8 MB')
   if any(s in title.lower() for s in ['just a moment','access denied','robot','not a bot','security check','denied access','captcha']): raise RuntimeError('bot wall: '+title)
   if raw.get('url','').startswith('chrome-error:'): raise RuntimeError('Chrome error page')
   if len(nodes)<5: raise RuntimeError('empty/incomplete AX tree: '+title)
   Path(f'crates/lift/fixtures/{slug}.json').write_bytes(snap.stdout)
   entry.update(status='captured',bytes=len(snap.stdout),title=title)
  except Exception as e:
   entry.update(status='skipped',reason=str(e))
  results.append(entry)
  Path('crates/lift/fixtures/manifest.json').write_text(json.dumps(results,indent=2)+'\n')
  print(json.dumps(entry),flush=True)
finally:
 subprocess.run([bin,'--background','close'],env=env)
