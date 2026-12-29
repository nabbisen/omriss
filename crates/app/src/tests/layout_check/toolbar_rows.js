// RFC-080 section 15.1 item 1: what the toolbar looks like now, for the rule "one row in every cell". One expression; its value
// is the result (headless Chromium reads it for the layout check, the Windows checks in the real WebView2). Keep it ASCII.
// rows: the rows the buttons that are shown stand in; qa*: where Quick Actions' button is; across: how far the toolbar scrolls
// sideways; numbers: the places in the order of leaving of the buttons that are left, ascending.
(() => {
  const tb = document.querySelector('.toolbar');
  const shown = Array.from(tb.querySelectorAll('button')).filter((b) => b.getBoundingClientRect().width > 0);
  const ys = new Set(shown.map((b) => Math.round(b.getBoundingClientRect().y)));
  const qa = tb.querySelector('#toolbar-quick-actions-btn').getBoundingClientRect();
  const numbers = shown.map((b) => Number(b.getAttribute('data-leaves') || 0)).filter((n) => n > 0).sort((a, b) => a - b);
  return { rows: ys.size, qaLeft: qa.left, qaRight: qa.right, qaWidth: qa.width, vw: innerWidth,
    across: tb.scrollWidth - tb.clientWidth, numbers };
})()
