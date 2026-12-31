// RFC-080 section 15.10 (PR 3b): is a message that waits ever covered? Run after the page's own script (`message_room.js`) has.
// For every row of the region that shows, and every button in it, a point inside the part of it that the region shows: what is the topmost
// thing there? It must be the row (or the button) itself. The same for the panel's Close. region/aside: their boxes. Keep it ASCII.
(() => {
  const box = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  const region = document.querySelector('main .message-region');
  const aside = document.querySelector('aside.document-map-pane.as-panel');
  const close = aside ? aside.querySelector('.document-map-hide') : null;
  const hits = [];
  const probe = (what, el, within) => {
    const r = el.getBoundingClientRect();
    const w = within ? within.getBoundingClientRect() : r;
    const left = Math.max(r.left, w.left), right = Math.min(r.right, w.right);
    const top = Math.max(r.top, w.top), bottom = Math.min(r.bottom, w.bottom);
    if (right - left < 2 || bottom - top < 2) { hits.push({ what: what, shown: false }); return; }
    // The start of it, where the panel would be, and its middle.
    for (const [x, y] of [[left + 1, top + (bottom - top) / 2], [(left + right) / 2, top + (bottom - top) / 2]]) {
      const at = document.elementFromPoint(x, y);
      hits.push({ what: what, shown: true, x: x, y: y, mine: !!at && el.contains(at), over: at ? (at.className || at.tagName) : null });
    }
  };
  if (region) {
    for (const row of region.children) {
      if (row.textContent.trim() === '') continue;
      probe('row ' + row.className, row, region);
      for (const b of row.querySelectorAll('button')) probe('button ' + b.textContent.trim(), b, region);
    }
  }
  if (close) probe('close', close, null);
  return {
    region: box(region),
    aside: box(aside),
    room: getComputedStyle(document.documentElement).getPropertyValue('--message-room'),
    hits: hits,
    rows: region ? Array.from(region.children).filter((r) => r.textContent.trim() !== '').length : 0,
  };
})()
