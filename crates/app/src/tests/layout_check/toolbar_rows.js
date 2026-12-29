// RFC-080 section 15.1 item 1: what the toolbar looks like now, for the rule "one row in every cell". One expression; its value
// is the result (headless Chromium reads it for the layout check, the Windows checks in the real WebView2). Keep it ASCII.
// rows: the rows the buttons that are shown stand in; qa*: where Quick Actions' button is; across: how far the toolbar scrolls
// sideways; numbers: the places in the order of leaving of the buttons that are left, ascending.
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
  const qa = tb.querySelector('#toolbar-quick-actions-btn').getBoundingClientRect();
  const numbers = shown.map((b) => Number(b.getAttribute('data-leaves') || 0)).filter((n) => n > 0).sort((a, b) => a - b);
  return { rows, qaLeft: qa.left, qaRight: qa.right, qaWidth: qa.width, vw: innerWidth,
    across: tb.scrollWidth - tb.clientWidth, numbers };
})()
