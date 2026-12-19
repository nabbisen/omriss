// RFC-079 section 3.3: what the layout check reads from a page. One expression, which gives a JSON
// string: `cargo test` evaluates it in headless Chromium and the Windows checks in the real WebView2.
// Keep it ASCII.
(() => {
  // What may overflow, and why. An entry names the elements and the kinds of finding it excuses.
  const allowed = [
    // "Wrap long lines" is off (RFC-083 section 15, item 2): a field keeps its lines as they are written, and
    // scrolls sideways. With it on, none of these may scroll: that is the setting working.
    {
      selector: '.no-wrap pre.raw-pre, .no-wrap pre.raw-pre code, .no-wrap textarea.body-editor, ' +
        '.no-wrap textarea.raw-editor, .no-wrap .structured-raw-editor, .no-wrap .structured-value-input',
      kinds: ['spills', 'scrolls'],
      why: 'Wrap long lines is off: the text keeps its lines as they are written, and scrolls sideways',
    },
    {
      selector: '.no-wrap .structured-value-grow',
      kinds: ['clipped'],
      why: 'Wrap long lines is off: the hidden copy that sizes the one-line field is clipped, the field scrolls',
    },
  ];

  const out = { width: innerWidth, height: innerHeight, boxes: [], findings: [], excused: [], small: [] };
  const name = (el) => {
    const classes = typeof el.className === 'string' ? el.className.trim() : '';
    return el.tagName.toLowerCase() + (classes ? '.' + classes.split(/\s+/).join('.') : '');
  };
  const report = (el, kind, by) => {
    const entry = allowed.find((a) => a.kinds.includes(kind) && el.matches(a.selector));
    (entry ? out.excused : out.findings).push(kind + ' ' + name(el) + ' ' + by);
  };
  // Cut-off text can still be had if the element, or one around it, says all of it in a title or label.
  const saidElsewhere = (el) => {
    const text = el.textContent.trim();
    // A symbol that stands for a control is not text: its name is the control's label.
    if (!/[\p{L}\p{N}]/u.test(text) && el.getAttribute('aria-label')) return true;
    for (let e = el; e; e = e.parentElement) {
      for (const attribute of ['title', 'aria-label']) {
        const value = e.getAttribute(attribute);
        if (text && value && value.includes(text)) return true;
      }
    }
    return false;
  };

  for (const el of document.querySelectorAll('#main *')) {
    const r = el.getBoundingClientRect();
    if (!r.width && !r.height) continue;
    const style = getComputedStyle(el);
    if (style.visibility === 'hidden') continue;
    out.boxes.push(
      [name(el), r.x.toFixed(2), r.y.toFixed(2), r.width.toFixed(2), r.height.toFixed(2),
        style.fontSize, style.lineHeight].join(' '));

    if (r.right > innerWidth + 0.5 || r.left < -0.5) {
      report(el, 'beyond', Math.round(r.left) + '..' + Math.round(r.right));
    }
    const across = el.scrollWidth - el.clientWidth;
    if (el.clientWidth > 0 && across > 1) {
      const x = style.overflowX;
      if (x === 'visible') report(el, 'spills', '+' + across);
      else if (x === 'auto' || x === 'scroll') report(el, 'scrolls', '+' + across);
      else if (!saidElsewhere(el)) report(el, 'clipped', 'across +' + across);
    }
    const down = el.scrollHeight - el.clientHeight;
    const y = style.overflowY;
    if (el.clientHeight > 0 && down > 1 && (y === 'hidden' || y === 'clip') && !saidElsewhere(el)) {
      report(el, 'clipped', 'down +' + down);
    }
  }

  // Recorded, not judged, until RFC-080 sets the minimum (RFC-079 section 7.3).
  const targets = '#main button, #main input, #main select, #main [role=menuitem], #main [role=button]';
  for (const el of document.querySelectorAll(targets)) {
    const r = el.getBoundingClientRect();
    if (r.width && (r.width < 24 || r.height < 24)) {
      out.small.push(name(el) + ' ' + Math.round(r.width) + 'x' + Math.round(r.height));
    }
  }
  return JSON.stringify(out);
})()
