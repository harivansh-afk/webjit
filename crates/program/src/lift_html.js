(html, base) => {
  const doc = new DOMParser().parseFromString(html, 'text/html');
  const title = doc.querySelector('title')?.textContent.trim() || '';
  doc.querySelectorAll('script,style,noscript,template,svg,[hidden],[aria-hidden="true"]').forEach(n => n.remove());
  const root = doc.querySelector('main,[role="main"]') || doc.querySelector('article,#main,#content,.main-content') || doc.body;
  if (!root) throw Error('SSR response has no document body');
  root.querySelectorAll('header,nav,footer').forEach(n => n.remove());
  const clean = n => n.textContent.replace(/\s+/g, ' ').trim();
  const headings = [...root.querySelectorAll('h1,h2,h3,h4,h5,h6,[role="heading"]')].map(clean).filter(Boolean);
  const links = [], seen = new Set();
  for (const n of root.querySelectorAll('a[href]')) {
    const text = clean(n); let u; try { u = new URL(n.getAttribute('href'), base); } catch { continue; }
    const key = text + '\n' + u.href;
    if (text && ['http:', 'https:'].includes(u.protocol) && !seen.has(key)) { links.push({text, href:u.href}); seen.add(key); }
  }
  const tables = [...root.querySelectorAll('table')].map(table => {
    const grid = [], rows = [...table.querySelectorAll('tr')]; let width = 0;
    rows.forEach((row, ri) => { grid[ri] ||= []; let ci=0;
      for (const cell of row.querySelectorAll('th,td')) {
        while (grid[ri][ci] !== undefined) ci++;
        const w=Math.max(1,Math.min(100,parseInt(cell.getAttribute('colspan'))||1));
        const h=Math.max(1,Math.min(100,parseInt(cell.getAttribute('rowspan'))||1));
        for (let dy=0;dy<h;dy++) { grid[ri+dy] ||= []; for(let dx=0;dx<w;dx++) grid[ri+dy][ci+dx]=clean(cell); }
        ci+=w; width=Math.max(width,ci);
      }
    });
    return rows.map((_,r)=>Array.from({length:width},(_,c)=>grid[r]?.[c]||''));
  });
  const text_blocks = [...new Set([...root.querySelectorAll('p,li,dt,dd,pre,blockquote,address')].map(clean).filter(Boolean))];
  const full = clean(root); if(full && !text_blocks.includes(full)) text_blocks.push(full);
  return {title, headings, links, tables, text_blocks};
}
