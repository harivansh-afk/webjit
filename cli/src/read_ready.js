function() {
  const visible = e => {
    if (!(e instanceof Element)) return false;
    const s = getComputedStyle(e);
    if (s.display === 'none' || s.visibility === 'hidden' || s.visibility === 'collapse' ||
        ![...e.getClientRects()].some(r => r.width > 0 && r.height > 0)) return false;
    for (let p = e; p; p = p.parentElement) {
      if (getComputedStyle(p).opacity === '0') return false;
    }
    return true;
  };
  const area = e => { const r = e.getBoundingClientRect(); return r.width * r.height; };
  let root = this instanceof Element ? this : (this instanceof Document ? this.body : null);
  if (!root) {
    const mains = [...document.querySelectorAll('main,[role="main"]')].filter(visible);
    const landmarks = mains.length ? mains :
      [...document.querySelectorAll('article,[role="region"],section[aria-label],form')].filter(visible);
    root = landmarks.sort((a,b) => area(b)-area(a))[0] || document.body;
  }
  if (!root || !root.isConnected) return {reason: 'target detached'};
  const state = window.__bduReadState ||= new WeakMap();
  let q = state.get(root);
  if (!q) {
    q = {idle: performance.now()};
    q.observer = new MutationObserver(() => { q.idle = performance.now(); });
    q.observer.observe(root, {subtree:true, childList:true, characterData:true, attributes:true});
    state.set(root, q);
  }
  // Filter cheap marker predicates before forcing style/layout on a large subtree.
  const elements = [root, ...root.querySelectorAll('*')];
  const busyText = /\b(loading|skeleton|placeholder)\b/i;
  const loadingText = () => {
    if (!busyText.test(root.innerText || '')) return false;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    let node, leafMatch = false;
    while ((node = walker.nextNode())) {
      if (busyText.test(node.textContent || '')) {
        leafMatch = true;
        if (visible(node.parentElement)) return true;
      }
    }
    // A loading word split across inline text nodes is conservatively busy.
    return !leafMatch;
  };
  let reason = '';
  if (root.closest('[aria-busy="true"]') ||
      elements.some(e => e.getAttribute('aria-busy') === 'true' && visible(e)))
    reason = 'aria-busy=true';
  else if (elements.some(e =>
      (['progressbar','spinner'].includes(e.getAttribute('role')) ||
       /(^|[\s_-])(skeleton|placeholder|spinner)([\s_-]|$)/i.test(
         (typeof e.className === 'string' ? e.className : '') + ' ' + e.id)) && visible(e)))
    reason = 'visible skeleton, placeholder, spinner or progressbar';
  else if (loadingText())
    reason = 'visible Loading/skeleton/placeholder text';
  else if (performance.now() - q.idle < 300)
    reason = 'subtree mutated within 300 ms';
  return {reason};
}
