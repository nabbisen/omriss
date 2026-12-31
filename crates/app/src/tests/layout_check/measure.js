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
    // The words a field is named by (RFC-079 section 9 item 1) are for a screen reader and have no box to see: a box of
    // one pixel, clipped by construction. Nothing else with this class, and nothing else that is clipped, is excused.
    {
      selector: 'span.visually-hidden',
      kinds: ['clipped'],
      why: 'the words a field is named by are for a screen reader: they have no box to see, by construction',
    },
    // The announcer (RFC-080 section 15.10) is the words of a message that arrives, for a screen reader: a box of one pixel with its words
    // clipped by construction, and no box to see. Only what is in it is excused, and only for this.
    {
      selector: '.announcer, .announcer *',
      kinds: ['clipped', 'spills', 'beyond'],
      why: 'the announcer is for a screen reader: its words are in a box of one pixel, by construction',
    },
    // A one-line field holds the person's text and scrolls it, as every field does (RFC-080 section 15.14, F): a value longer than its field
    // is not a fault. Only the value is excused: a field with no value shows its placeholder, which cannot be scrolled to, so a placeholder
    // that is cut is a finding like a label or a button that is cut.
    {
      selector: 'input',
      kinds: ['clipped'],
      when: (el) => el.value !== '',
      why: 'a field holds the text the person typed and scrolls it; the value may be longer than the field',
    },
  ];

  const out = { width: innerWidth, height: innerHeight, boxes: [], findings: [], excused: [], small: [] };
  const name = (el) => {
    const classes = typeof el.className === 'string' ? el.className.trim() : '';
    return el.tagName.toLowerCase() + (classes ? '.' + classes.split(/\s+/).join('.') : '');
  };
  const report = (el, kind, by) => {
    const entry = allowed.find((a) => a.kinds.includes(kind) && el.matches(a.selector) && (!a.when || a.when(el)));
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

  // A placeholder is not part of the field's scrollable width, so the box says nothing of it: its text is measured as it is drawn (one line,
  // in the field's own font) against the room inside the field. Cut, it cannot be scrolled to (RFC-080 section 15.14, F).
  const placeholderCut = (el, style) => {
    if (el.tagName !== 'INPUT' || el.value !== '' || !el.placeholder) return 0;
    const probe = document.createElement('span');
    probe.textContent = el.placeholder;
    probe.style.cssText = 'position:absolute;visibility:hidden;white-space:pre;left:0;top:0;font:' + style.font +
      ';letter-spacing:' + style.letterSpacing + ';word-spacing:' + style.wordSpacing;
    document.body.appendChild(probe);
    const width = probe.getBoundingClientRect().width;
    document.body.removeChild(probe);
    const room = el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    return Math.ceil(width - room);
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
    const cut = el.clientWidth > 0 ? placeholderCut(el, style) : 0;
    if (cut > 1) report(el, 'clipped', 'across +' + cut + ' (its placeholder)');
    const down = el.scrollHeight - el.clientHeight;
    const y = style.overflowY;
    if (el.clientHeight > 0 && down > 1 && (y === 'hidden' || y === 'clip') && !saidElsewhere(el)) {
      report(el, 'clipped', 'down +' + down);
    }
  }

  // The page itself (RFC-080 section 15.6): wider than its window is a finding whatever makes it so, inside #main or outside it. The
  // loop above looks at what is inside #main; the root's own scrollable overflow holds everything the page has.
  const root = document.documentElement;
  const wider = root.scrollWidth - root.clientWidth;
  if (wider > 1) out.findings.push('wider html +' + wider);

  // Targets (RFC-080 section 5.4.7, ruled in 11.1.8): 32 px at 100 %, growing with the text size, and 44 px from
  // about 137 % (WCAG 2.5.5). What is pressed is a control, or the label that holds it (a radio button's circle is
  // 13 px; the label around it is what a finger meets).
  const scale = parseFloat(getComputedStyle(document.documentElement).fontSize) / 16;
  const least = Math.max(32 * scale, scale >= 1.37 ? 44 : 0);
  out.least = Math.round(least * 10) / 10;
  const targets = '#main button, #main input, #main select, #main [role=menuitem], #main [role=button]';
  const seen = new Set();
  for (const control of document.querySelectorAll(targets)) {
    const el = control.closest('label') || control;
    if (seen.has(el)) continue;
    seen.add(el);
    const r = el.getBoundingClientRect();
    if (r.width && (r.width < least - 0.5 || r.height < least - 0.5)) {
      out.small.push(name(el) + ' ' + Math.round(r.width) + 'x' + Math.round(r.height));
    }
  }
  return JSON.stringify(out);
})()
