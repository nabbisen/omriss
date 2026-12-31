// RFC-080 section 15.1 item 4: where the region of waiting messages is, and what it is made of. One expression; its value is the result.
// Keep it ASCII.
// region: the region's box, its scroll height and client height, its overflow-y; column: the Writing Area's box (the column the region is a
// third of at most); crumb: the breadcrumb's bottom (null when the page has none); rows: each row of the region in the order it stands in
// the page, with its box, class and the boxes of its buttons; aside: the Map panel's box (null when there is none); across: how far the
// page scrolls sideways; rem: one rem in pixels; columnScrolls: how far the column can scroll; columnScrolled: how far it is scrolled.
(() => {
  const box = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  const region = document.querySelector('.message-region');
  const main = document.querySelector('main');
  const root = document.documentElement;
  const crumb = document.querySelector('.breadcrumb');
  const aside = document.querySelector('aside.document-map-pane');
  const rows = region ? Array.from(region.children).map((el) => ({
    cls: el.className,
    role: el.getAttribute('role'),
    empty: el.textContent.trim() === '',
    box: box(el),
    buttons: Array.from(el.querySelectorAll('button')).map((b) => ({ text: b.textContent.trim(), box: box(b) })),
  })) : [];
  return {
    region: box(region),
    scrollHeight: region ? region.scrollHeight : 0,
    clientHeight: region ? region.clientHeight : 0,
    overflowY: region ? getComputedStyle(region).overflowY : null,
    position: region ? getComputedStyle(region).position : null,
    column: box(main),
    columnClient: main ? main.clientHeight : 0,
    columnScrolls: main ? main.scrollHeight - main.clientHeight : 0,
    columnScrolled: main ? main.scrollTop : 0,
    crumbBottom: crumb ? crumb.getBoundingClientRect().bottom : null,
    rows: rows,
    aside: box(aside),
    rem: parseFloat(getComputedStyle(root).fontSize),
    across: Math.max(root.scrollWidth, document.body.scrollWidth) - root.clientWidth,
  };
})()
