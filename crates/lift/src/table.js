function() {
    const root = this;
    const visible = e => e.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !e.closest('[aria-hidden=true],[inert]');
    const role = e => e.getAttribute('role');
    const semantic = e => e.matches('table,[role=table],[role=grid],[role=treegrid]');
    const children = e => Array.from(e.children).filter(visible);
    const signature = e => children(e).map(c => c.tagName + ':' + (role(c)||'')).join('|');
    const repeated = e => {
        const rows = children(e);
        return rows.length >= 2 && children(rows[0]).length >= 2 && rows.every(r => signature(r) === signature(rows[0]));
    };
    let table = semantic(root) || repeated(root) ? root : null;
    if (!table) {
        const candidates = Array.from(root.querySelectorAll('table,[role=table],[role=grid],[role=treegrid]')).filter(visible);
        if (candidates.length > 1) throw Error('multiple tables; select one with find(..., by="css")');
        table = candidates[0];
    }
    if (!table) {
        const candidates = Array.from(root.querySelectorAll('div,section')).filter(e => visible(e) && repeated(e));
        const outer = candidates.filter(e => !candidates.some(p => p !== e && p.contains(e)));
        if (outer.length > 1) throw Error('multiple repeated grids; select one with find(..., by="css")');
        table = outer[0];
    }
    if (!table) throw Error('no table or repeated rows found; choose a table/grid container');
    const native = table.tagName === 'TABLE';
    const aria = !native && semantic(table);
    const rows = native ? Array.from(table.rows).filter(visible) : aria
        ? Array.from(table.querySelectorAll('[role=row]')).filter(e => visible(e) && e.closest('[role=grid],[role=table],[role=treegrid]') === table)
        : children(table);
    const text = e => {
        const walker = document.createTreeWalker(e,NodeFilter.SHOW_TEXT);
        const parts = [];
        while(walker.nextNode()) {
            const n = walker.currentNode;
            if (visible(n.parentElement) && !n.parentElement.closest('script,style,template')) parts.push(n.textContent);
        }
        return parts.join(' ').replace(/\s+/g,' ').trim();
    };
    const material = rows.map((row,index) => {
        const cells = native ? Array.from(row.cells).filter(visible) : aria
            ? Array.from(row.querySelectorAll('[role=cell],[role=gridcell],[role=columnheader],[role=rowheader]')).filter(e => visible(e) && e.closest('[role=row]') === row)
            : children(row);
        return cells.map(c => ({
            text:text(c),
            header: native ? c.tagName === 'TH' && c.getAttribute('scope') !== 'row' && !c.closest('tbody') : aria ? role(c) === 'columnheader' : role(c) === 'columnheader' || /(?:^|[-_ ])(?:headers?|thead)(?:$|[-_ ])/i.test(row.className) || c.hasAttribute('data-header'),
            label:c.getAttribute('data-label') || c.getAttribute('data-column') || c.getAttribute('data-field') || '',
            rowspan:native && c.getAttribute('rowspan') === '0' ? Array.from(row.parentElement.children).filter(r=>r.tagName==='TR').length - Array.from(row.parentElement.children).indexOf(row) : Number(c.getAttribute(native?'rowspan':'aria-rowspan') ?? 1),
            colspan:Number(c.getAttribute(native?'colspan':'aria-colspan') ?? 1),
            column:Number(c.getAttribute('aria-colindex') || 0)
        }));
    });
    // Browser inserts tbody for header rows written without thead. A leading all-th row is a header.
    if (native) {
        for(let i=0;i<rows.length;i++) {
            if (Array.from(rows[i].cells).every(c => c.tagName === 'TH' && c.getAttribute('scope') !== 'row')) material[i].forEach(c => c.header=true);
            else break;
        }
    }
    return {locale:document.documentElement.lang || navigator.language,rows:material};
}
