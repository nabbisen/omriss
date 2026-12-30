// RFC-080 section 15.1 item 1: what the toolbar looks like now, for the rule "one row in every cell". One expression; its value
// is the result (headless Chromium reads it for the layout check, the Windows checks in the real WebView2). Keep it ASCII.
// rows: the rows the buttons that are shown stand in; qaLeft, qaRight: where Quick Actions' button is **in the toolbar's own box**
// (0 is the toolbar's left edge, so a page that is scrolled does not move the reading: RFC-080 section 15.4); barWidth: the toolbar's
// width, to be the window's; across: how far the toolbar scrolls sideways; numbers: the places in the order of leaving of the buttons
// that are left, ascending; page: where the page is, for a reading that is not what it should be.
(() => {
  const tb = document.querySelector('.toolbar');
  const shown = Array.from(tb.querySelectorAll('button')).filter((b) => b.getBoundingClientRect().width > 0);
  // A row is the buttons whose centers are within half a button's height of each other: buttons of different heights (a word
  // set in a fallback font is taller) are centered in a row, so their tops differ in one row.
  const boxes = shown.map((b) => b.getBoundingClientRect()).sort((p, q) => p.top + p.height / 2 - (q.top + q.height / 2));
  const half = Math.min(...boxes.map((r) => r.height)) / 2;
  let rows = 0;
  let last = -Infinity;
  for (const r of boxes) {
    const c = r.top + r.height / 2;
    if (c - last > half) rows += 1;
    last = c;
  }
  const bar = tb.getBoundingClientRect();
  const qa = tb.querySelector('#toolbar-quick-actions-btn').getBoundingClientRect();
  const numbers = shown.map((b) => Number(b.getAttribute('data-leaves') || 0)).filter((n) => n > 0).sort((a, b) => a - b);
  // Where the page itself is, for a reading that is not where the toolbar should be (RFC-080 section 15.4): how far the page and
  // each ancestor of the toolbar is scrolled, how wide each is, the toolbar's own box, and where the focus is.
  const around = [];
  for (let el = tb.parentElement; el; el = el.parentElement) {
    if (el.scrollLeft !== 0 || el.scrollWidth > el.clientWidth) {
      around.push(el.tagName.toLowerCase() + (el.className ? '.' + el.className : '') + ' scrollLeft=' + el.scrollLeft
        + ' scrollWidth=' + el.scrollWidth + ' clientWidth=' + el.clientWidth);
    }
  }
  const active = document.activeElement;
  return { rows, qaLeft: qa.left - bar.left, qaRight: qa.right - bar.left, qaWidth: qa.width, barWidth: bar.width, vw: innerWidth,
    across: tb.scrollWidth - tb.clientWidth, numbers,
    page: { scrollX: scrollX, scrollY: scrollY, barLeft: bar.left, barRight: bar.right, around,
      active: active ? active.tagName.toLowerCase() + (active.id ? '#' + active.id : '') : 'none' } };
})()
