// RFC-080 section 15.10 (PR 3b): a message that waits is never covered by the Map panel. The panel opens over the start edge of the
// Writing Area, as tall as the area; the region of messages stands at the top of the area's column. So the panel's top follows the
// region's bottom: this script tells the style sheet how far down that is (`--message-room`, on the root), and `.as-panel` starts there
// (`inset-block-start`). With no message the region has no height, and the panel starts at the top, as it did.
// Constant: no data of the document or of the person is in it. Installed once; a new install ends the old one.
(() => {
  if (window.__omrissMessageRoom && window.__omrissMessageRoom.dispose) window.__omrissMessageRoom.dispose();
  const root = document.documentElement;
  let watched = null;
  let queued = 0;
  const apply = () => {
    queued = 0;
    const region = document.querySelector('.body > main .message-region');
    const body = document.querySelector('.body');
    let room = 0;
    if (region && body) {
      const box = region.getBoundingClientRect();
      if (box.height > 0) room = Math.max(0, Math.ceil(box.bottom - body.getBoundingClientRect().top));
    }
    const text = room + 'px';
    if (root.style.getPropertyValue('--message-room') !== text) root.style.setProperty('--message-room', text);
    if (region !== watched) {
      if (watched) sizes.unobserve(watched);
      watched = region;
      if (region) sizes.observe(region);
    }
  };
  const later = () => { if (!queued) queued = requestAnimationFrame(apply); };
  const sizes = new ResizeObserver(later);
  const changes = new MutationObserver(later);
  changes.observe(root, { childList: true, subtree: true });
  window.addEventListener('resize', later);
  document.addEventListener('scroll', later, true);
  window.__omrissMessageRoom = {
    dispose: () => {
      changes.disconnect();
      sizes.disconnect();
      window.removeEventListener('resize', later);
      document.removeEventListener('scroll', later, true);
      if (queued) cancelAnimationFrame(queued);
      root.style.removeProperty('--message-room');
    },
  };
  apply();
})();
