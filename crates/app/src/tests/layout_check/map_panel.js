// RFC-080 section 15.1 item 3: where the Document Map's panel is, and where the Writing Area is, for the rule "the panel never squeezes the
// Writing Area". One expression; its value is the result. Keep it ASCII.
// body: the class of the body; main: the Writing Area's box; aside: the Map's box (null when there is none); strip: the strip's box;
// toolbarBottom, statusTop: the bars the panel is between; rem: one rem in pixels; across: how far the page scrolls sideways;
// active: where the keyboard is (inAside, isStrip, inMain), for the Windows check.
(() => {
  const box = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width };
  };
  const body = document.querySelector('.body');
  const aside = document.querySelector('aside.document-map-pane');
  const root = document.documentElement;
  const on = document.activeElement;
  return {
    body: body ? body.className : null,
    main: box(document.querySelector('main')),
    aside: box(aside),
    asideClass: aside ? aside.className : null,
    strip: box(document.querySelector('.map-strip')),
    bodyBox: box(body),
    toolbarBottom: document.querySelector('.toolbar').getBoundingClientRect().bottom,
    statusTop: document.querySelector('.statusbar').getBoundingClientRect().top,
    rem: parseFloat(getComputedStyle(root).fontSize),
    vw: innerWidth,
    across: Math.max(root.scrollWidth, document.body.scrollWidth) - root.clientWidth,
    active: { inAside: !!(on && on.closest('aside.document-map-pane')), isStrip: !!(on && on.classList.contains('map-strip')),
      inMain: !!(on && on.closest('main')), tag: on ? on.tagName.toLowerCase() : 'none' },
  };
})()
