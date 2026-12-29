// RFC-080 section 15 point 1, 3 and 5: what the layout investigation reads from a page, beside measure.js. One expression,
// which gives a value that is JSON-stringified by the caller. Keep it ASCII. A measurement, not a rule: nothing here fails.
(() => {
  const q = (s) => document.querySelector(s);
  // The measuring script's own result sits at the end of the body, one very long line: it is not the page.
  const pres = [...document.querySelectorAll('pre#omriss-layout')];
  for (const pre of pres) pre.remove();
  const box = (e) => {
    if (!e) return null;
    const b = e.getBoundingClientRect();
    return { x: +b.x.toFixed(1), y: +b.y.toFixed(1), w: +b.width.toFixed(1), h: +b.height.toFixed(1),
      right: +b.right.toFixed(1), bottom: +b.bottom.toFixed(1) };
  };
  const root = parseFloat(getComputedStyle(document.documentElement).fontSize);
  const out = { root, vw: innerWidth, vh: innerHeight };
  const word = (e) => e.textContent.replace(/\s+/g, ' ').trim();

  // The page: does it scroll sideways or down, and what is the last thing on it.
  out.page = {
    scrollW: document.documentElement.scrollWidth, scrollH: document.documentElement.scrollHeight,
    bodyScrollW: document.body.scrollWidth, mainScrollW: q('#main') ? q('#main').scrollWidth : 0,
  };

  // The toolbar: every control in order, where it is, and how many rows it takes.
  const tb = q('.toolbar');
  if (tb) {
    const items = [];
    for (const e of tb.querySelectorAll('button, .dirty-indicator, .toolbar-sep, .spacer')) {
      const b = e.getBoundingClientRect();
      const fs = parseFloat(getComputedStyle(e).fontSize) || root;
      const kind = e.tagName === 'BUTTON' ? 'button' : e.className.split(' ')[0];
      items.push({ kind, id: e.id || '', word: kind === 'button' ? word(e) : '', icon: !!e.querySelector('.icon'),
        x: +b.x.toFixed(1), y: +b.y.toFixed(1), w: +b.width.toFixed(2), h: +b.height.toFixed(1), fs,
        em: +(b.width / fs).toFixed(2) });
    }
    const tops = [...new Set(items.filter((i) => i.kind === 'button').map((i) => Math.round(i.y)))];
    out.toolbar = { box: box(tb), rows: tops.length, items };

    // Its natural width: the width at which it first wraps is the width it would take in one row. A clone out of the
    // flow, no wrap, as wide as its contents. First as it is, then with the word taken off every button that has a
    // picture beside it (a button with no picture is its word).
    const c = tb.cloneNode(true);
    c.style.cssText = 'position:absolute;left:0;top:0;visibility:hidden;flex-wrap:nowrap;width:max-content;margin:0';
    tb.parentNode.insertBefore(c, tb);
    out.toolbar.naturalWidth = +c.getBoundingClientRect().width.toFixed(2);
    const buttons = [...c.querySelectorAll('button')];
    const full = buttons.map((b) => b.getBoundingClientRect().width);
    const without = [];
    for (const b of buttons) {
      if (!b.querySelector('.icon')) { without.push(null); continue; }
      for (const n of [...b.childNodes]) if (n.nodeType === 3) n.textContent = '';
      for (const n of [...b.childNodes]) if (n.nodeType === 1 && !n.classList.contains('icon')) n.style.display = 'none';
      without.push(b.getBoundingClientRect().width);
    }
    out.toolbar.naturalWidthWithoutWords = +c.getBoundingClientRect().width.toFixed(2);
    out.toolbar.withoutWord = buttons.map((b, i) => ({ word: word(tb.querySelectorAll('button')[i]),
      full: +full[i].toFixed(2), without: without[i] === null ? null : +without[i].toFixed(2) }));
    c.remove();
  }

  // The two panes and what they sit in.
  const map = q('.document-map-pane');
  const strip = q('.map-strip');
  const writing = q('main.main-pane, main.focused-content-pane, main');
  out.map = box(map);
  out.strip = box(strip);
  out.writing = box(writing);
  out.row = map && map.parentElement ? Object.assign(box(map.parentElement), { scrollW: map.parentElement.scrollWidth,
    clientW: map.parentElement.clientWidth }) : null;
  const status = q('.statusbar');
  out.status = box(status);

  // The breadcrumb: is any crumb cut, and does it say so.
  const bc = q('.breadcrumb');
  if (bc) {
    const crumbs = [];
    for (const e of bc.querySelectorAll('.crumb-btn, .here')) {
      crumbs.push({ word: word(e), client: e.clientWidth, scroll: e.scrollWidth, cut: e.scrollWidth - e.clientWidth > 1 });
    }
    out.breadcrumb = { box: box(bc), ellipsis: !!bc.querySelector('.ellipsis'), crumbs,
      cut: crumbs.some((c) => c.cut) || !!bc.querySelector('.ellipsis'),
      up: box(bc.querySelector('.breadcrumb-up')) };
  }
  for (const pre of pres) document.body.appendChild(pre);
  return out;
})()
