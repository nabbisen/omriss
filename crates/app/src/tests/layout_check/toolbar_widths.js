// RFC-080 section 15.1 item 1: how wide the toolbar has to be for the buttons that stay. One expression; its value is the
// result (the check reads it from headless Chromium, the Windows checks from the real WebView2). Keep it ASCII.
// widths[j] is the width, in rem, of the toolbar's CONTENT (what a container query sees) with the first j buttons of the
// order of leaving taken away and everything else shown, in one row, with the unsaved marker if the page has it.
(() => {
  const tb = document.querySelector('.toolbar');
  const root = parseFloat(getComputedStyle(document.documentElement).fontSize);
  const own = getComputedStyle(tb);
  const padding = parseFloat(own.paddingLeft) + parseFloat(own.paddingRight);
  const clone = tb.cloneNode(true);
  clone.style.cssText = 'position:absolute;left:0;top:0;visibility:hidden;flex-wrap:nowrap;width:max-content;margin:0;' +
    'container-type:normal';
  tb.parentNode.insertBefore(clone, tb);
  const leaving = Array.from(clone.querySelectorAll('[data-leaves]'));
  const widths = [];
  for (let gone = 0; gone <= 10; gone++) {
    for (const e of leaving) e.style.display = Number(e.getAttribute('data-leaves')) <= gone ? 'none' : '';
    widths.push(Math.round(((clone.getBoundingClientRect().width - padding) / root) * 1000) / 1000);
  }
  clone.remove();
  const unsaved = !!tb.querySelector('.dirty-indicator');
  return { root, unsaved, widths };
})()
