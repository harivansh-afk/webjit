"""Compatibility adapter for the compiler HTML-lift ABI.

Kept identical to jit/ssr.py from the compiler second pass (not yet merged).
Lift server-rendered main-landmark content without browser execution.
"""
from urllib.parse import urljoin, urlsplit
from selectolax.lexbor import LexborHTMLParser as HTMLParser


def lift_html(html, url):
    if not isinstance(html,str):raise ValueError('SSR response is not HTML text')
    tree=HTMLParser(html)
    title=tree.css_first('title')
    title=title.text(strip=True) if title else ''
    for node in tree.css('script,style,noscript,template,svg,[hidden],[aria-hidden="true"]'):
        node.decompose()
    root=tree.css_first('main,[role="main"]') or tree.css_first('article,#main,#content,.main-content') or tree.body
    if root is None:raise ValueError('SSR response has no document body')
    for node in root.css('header,nav,footer'):node.decompose()
    clean=lambda n:' '.join(n.text(separator=' ',strip=True).split())
    headings=[clean(n) for n in root.css('h1,h2,h3,h4,h5,h6,[role="heading"]') if clean(n)]
    links=[];seen=set()
    for n in root.css('a[href]'):
        text=clean(n);href=urljoin(url,n.attributes.get('href',''))
        if text and urlsplit(href).scheme in ('http','https') and (text,href) not in seen:
            links.append(dict(text=text,href=href));seen.add((text,href))
    tables=[]
    for table in root.css('table'):
        grid={};rows=table.css('tr')
        for ri,row in enumerate(rows):
            ci=0
            for cell in row.css('th,td'):
                while (ri,ci) in grid:ci+=1
                try:
                    width=max(1,min(100,int(cell.attributes.get('colspan','1'))))
                    height=max(1,min(100,int(cell.attributes.get('rowspan','1'))))
                except ValueError:width=height=1
                for dy in range(height):
                    for dx in range(width):grid[ri+dy,ci+dx]=clean(cell)
                ci+=width
        width=max((c+1 for _,c in grid),default=0)
        tables.append([[grid.get((r,c),'') for c in range(width)] for r in range(len(rows))])
    blocks=[];seen=set()
    for n in root.css('p,li,dt,dd,pre,blockquote,address'):
        text=clean(n)
        if text and text not in seen:blocks.append(text);seen.add(text)
    # Many modern SSR pages put all readable content in div/span trees.
    # Preserve div/span-only values (prices, temperatures, scores), even when
    # the page also has paragraphs elsewhere in the same landmark.
    full=clean(root)
    if full and full not in seen:blocks.append(full)
    return dict(title=title,headings=headings,links=links,tables=tables,text_blocks=blocks)
