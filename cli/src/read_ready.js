function() {
  const visible = e => {
    if (!(e instanceof Element)) return false;
    const s = getComputedStyle(e);
    return s.display !== 'none' && s.visibility !== 'hidden' &&
      s.opacity !== '0' && e.getClientRects().length > 0;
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
  // A document AX ref resolves to Document, so use the selected landmark above.
  const state = window.__bduReadState ||= new WeakMap();
  let q = state.get(root);
  if (!q) {
    q = {idle: performance.now()};
    q.observer = new MutationObserver(() => { q.idle = performance.now(); });
    q.observer.observe(root, {subtree:true, childList:true, characterData:true, attributes:true});
    state.set(root, q);
  }
  const elements = [root, ...root.querySelectorAll('*')];
  let reason = '';
  if (root.closest('[aria-busy="true"]') ||
      elements.some(e => visible(e) && e.getAttribute('aria-busy') === 'true'))
    reason = 'aria-busy=true';
  else if (elements.some(e => visible(e) &&
      (['progressbar','spinner'].includes(e.getAttribute('role')) ||
       /(^|[\s_-])(skeleton|placeholder|spinner)([\s_-]|$)/i.test(
         (typeof e.className === 'string' ? e.className : '') + ' ' + e.id))))
    reason = 'visible skeleton, placeholder, spinner or progressbar';
  else if (/\b(loading|skeleton|placeholder)\b/i.test(root.innerText || ''))
    reason = 'visible Loading/skeleton/placeholder text';
  else if (performance.now() - q.idle < 300)
    reason = 'subtree mutated within 300 ms';
  return {reason};
}
