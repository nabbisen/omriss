// RFC-080 section 15.5 (PR 1e): where the page is, and whether it is wider than the window. One expression, which gives an
// object; the caller stringifies it. A measurement, not a rule: nothing here fails. Keep it ASCII.
// It does not scroll the page and it does not touch the result of the layout check (`pre#omriss-layout`, one very long line,
// which is the layout check's own and not the page's): the page's width is read with that element out of it, and put back.
(() => {
  const de = document.documentElement;
  const name = (el) => {
    const classes = typeof el.className === 'string' ? el.className.trim() : '';
    return el.tagName.toLowerCase() + (classes ? '.' + classes.split(/\s+/).join('.') : '');
  };
  const result = document.getElementById('omriss-layout');
  const next = result ? result.nextSibling : null;
  const parent = result ? result.parentNode : null;
  if (result) result.remove();
  const out = {
    vw: innerWidth, vh: innerHeight, scrollX: window.scrollX, scrollY: window.scrollY,
    htmlScrollW: de.scrollWidth, htmlClientW: de.clientWidth, bodyScrollW: document.body.scrollWidth,
    overflowX: [getComputedStyle(de).overflowX, getComputedStyle(document.body).overflowX],
  };
  const main = document.getElementById('main');
  out.mainScrollW = main ? main.scrollWidth : null;
  // What reaches past the window on the right: the elements that make the page wider than it, widest first.
  out.past = [...document.querySelectorAll('body *')]
    .map((el) => [el, el.getBoundingClientRect()])
    .filter(([el, r]) => r.width > 0 && r.right > innerWidth + 0.5)
    .sort((a, b) => b[1].right - a[1].right)
    .slice(0, 6)
    .map(([el, r]) => name(el) + ' ' + Math.round(r.left) + '..' + Math.round(r.right));
  // What the body holds besides the layout check's own result and scripts: measure.js looks at what is inside #main.
  out.bodyHolds = [...document.body.children]
    .filter((el) => el !== result && el.tagName !== 'SCRIPT')
    .map(name);
  const bar = document.querySelector('.toolbar');
  const quick = document.getElementById('toolbar-quick-actions-btn');
  const box = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return [Math.round(r.left * 10) / 10, Math.round(r.right * 10) / 10];
  };
  out.bar = box(bar);
  out.quick = box(quick);
  const field = document.querySelector('textarea');
  out.field = field
    ? { box: box(field), scrollLeft: field.scrollLeft, scrollWidth: field.scrollWidth, clientWidth: field.clientWidth }
    : null;
  const active = document.activeElement;
  out.active = active && active !== document.body ? name(active) : 'body';
  if (result) parent.insertBefore(result, next);
  return out;
})()
