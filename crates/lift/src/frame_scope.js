function() {
  // OOPIFs can be absent from this session's Page.getFrameTree. Inspect the
  // owner elements too; a null contentDocument is not an empty document.
  let visited = 0, partial = false, crossOrigin = false;
  const scan = (root, depth) => {
    if (depth > 32) { partial = true; return; }
    const walker = root.ownerDocument?.createTreeWalker(root, 1) || document.createTreeWalker(root, 1);
    let node = root.nodeType === 1 ? root : walker.nextNode();
    for (; node; node = walker.nextNode()) {
      if (++visited > 100000) { partial = true; return; }
      if (!node.shadowRoot && node.tagName !== 'IFRAME' && node.tagName !== 'FRAME') continue;
      if (!node.checkVisibility({opacityProperty:true,visibilityProperty:true}) || node.closest('[aria-hidden=true],[inert]')) continue;
      if (node.shadowRoot) scan(node.shadowRoot, depth + 1);
      if (node.tagName === 'IFRAME' || node.tagName === 'FRAME') {
        try {
          if (node.contentDocument) scan(node.contentDocument, depth + 1);
          else { crossOrigin = true; partial = true; }
        } catch (_) { crossOrigin = true; partial = true; }
      }
    }
  };
  scan(this === window ? document : this, 0);
  return {partial, crossOrigin};
}
