(root, timeoutMs) => {
  const busy = node => {
    if (node.matches('[aria-busy="true"]') || node.querySelector('[aria-busy="true"]')) return true;
    const copy = node.cloneNode(true);
    copy.querySelectorAll('script,style,[hidden],[aria-hidden="true"],[role="progressbar"],.spinner,[class*="loading-spinner"]').forEach(n => n.remove());
    if (copy.matches('[role="progressbar"],.spinner')) return true;
    const text = (copy.innerText || copy.textContent || '').trim();
    if (/^loading(?:\s*\.{0,3}|…)?$/i.test(text)) return true;
    return !text && !copy.matches('input,select,textarea,button,img,video,canvas') && !copy.querySelector('input,select,textarea,button,img,video,canvas');
  };
  if (!busy(root)) return 'ready';
  return new Promise(resolve => {
    let timer;
    const done = value => { observer.disconnect(); clearTimeout(timer); resolve(value); };
    const observer = new MutationObserver(() => done('changed'));
    observer.observe(root, {subtree:true, childList:true, attributes:true, characterData:true});
    // Replacement of the selected subtree must also wake the next lookup.
    if (root.parentNode) observer.observe(root.parentNode, {childList:true});
    timer = setTimeout(() => done('capped'), timeoutMs);
  });
}
