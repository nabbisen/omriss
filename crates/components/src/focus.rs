//! RFC-059 §12: every programmatic focus move, in one place.
//!
//! **Rust declares, one script acts.** Components say in markup what focus
//! should do; one script, installed once by [`use_focus_script`], does it. No
//! component calls `document::eval` to move focus (`focus_path_tests` fails if
//! one does), and there is no per-overlay or per-transition focus code.
//!
//! | Markup | Meaning |
//! |---|---|
//! | `data-focus-scope="contain"` | a dialog, Quick Actions or a menu: takes initial focus, keeps Tab and Shift+Tab inside |
//! | `data-focus-scope="panel"` | the preview: takes its own place in the layout, takes initial focus, does **not** contain Tab. Anything drawn *over* other content is `contain` instead (§12.3a) |
//! | `data-focus-arrows` | on a scope: arrow keys, Home and End move between its controls |
//! | `autofocus` | the control a scope focuses first; otherwise its first focusable control |
//! | `data-focus-return="ID"` | on a control that opens a scope: focus returns to element `ID`, not to the control |
//! | `data-focus-take="N"` | on a control: it takes focus once for each new `N` (a section a row menu moved) |
//! | `data-focus-primary` | at most one per view: the view's primary surface, where focus falls back to |
//! | `data-focus-claim` | on an element: when it is **added** to the page, focus goes to the `data-focus-claim-target` inside it, if it has one (RFC-087 §8.5) |
//! | `data-focus-reveal` | on a claim target: a selector inside it, scrolled into view when the target takes focus |
//! | `data-focus-area="NAME"` | a part of the window the keyboard can be sent to: `toolbar`, `map`, `writing`, `preview` (RFC-081 §11.1.4) |
//! | `data-focus-go="WHERE:N"` | on the root: send the keyboard to `toolbar`, `map`, `writing`, or to the `next` / `previous` area, once for each new `N` ([`AreaRequest`]) |
//!
//! `autofocus` is not honoured by the WebView on its own (Task 019), which is
//! why the script looks it up and focuses it. Shortcuts stay in Rust on
//! `div.app`; the script only decides focus, and so needs no keymap.

use dioxus::prelude::*;
use omriss_ui::Part;

/// The installed script. A `MutationObserver` gives a newly added scope its
/// initial focus and restores focus that was lost; a capture-phase `keydown` listener keeps Tab (and, where the
/// scope asks, the arrow keys) inside the topmost `contain` scope.
pub const FOCUS_SCRIPT: &str = r#"
(() => {
  if (window.__omrissFocus) return;
  window.__omrissFocus = {};

  const FOCUSABLE =
    'button:not([disabled]), input:not([disabled]), select:not([disabled]), ' +
    'textarea:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';

  const visible = (el) =>
    !el.hidden && el.getClientRects().length > 0 &&
    window.getComputedStyle(el).visibility !== 'hidden';

  const focusables = (scope) =>
    Array.from(scope.querySelectorAll(FOCUSABLE)).filter(visible);

  // Input types that are not text: a checkbox, a radio or a button has no caret.
  const NON_TEXT = ['button', 'checkbox', 'radio', 'submit', 'reset', 'file',
                    'color', 'range', 'image', 'hidden'];
  const isTextInput = (el) =>
    !!el && el.tagName === 'INPUT' && !NON_TEXT.includes((el.type || 'text').toLowerCase());
  // A control with a caret: it keeps the arrows, Home and End.
  const isEditable = (el) =>
    !!el && (el.isContentEditable || el.tagName === 'TEXTAREA' || isTextInput(el));

  // Containment is the topmost `contain` scope: the last in document order.
  const topmost = () => {
    const all = document.querySelectorAll('[data-focus-scope="contain"]');
    return all.length ? all[all.length - 1] : null;
  };

  // `[autofocus]` first: querySelectorAll returns document order, not
  // selector-list order, so a preferred control that is not first has to be
  // looked up on its own.
  const firstControl = (scope) => {
    const preferred = scope.querySelector('[autofocus]');
    if (preferred && visible(preferred)) return preferred;
    return focusables(scope)[0] || null;
  };

  // Two frames: a re-render the opening action triggers lands inside the first
  // (the structure dialogs hit this), and the second fires after that patch.
  const enter = (scope) => {
    requestAnimationFrame(() => requestAnimationFrame(() => {
      if (!scope.isConnected || scope.contains(document.activeElement)) return;
      (firstControl(scope) || scope).focus();
    }));
  };

  // ── Restoration (§12.2 step 2) ──────────────────────────────────────────
  // The WebView leaves focus on <body> when the focused element is removed and
  // fires no blur or focusout, so removal is what the observer watches.
  //
  // A focused control that becomes `disabled` is lost the same way: a toolbar
  // button whose last step has just been taken (Undo, Redo, Back, Forward). Chromium
  // then sends keys to <body>, where no shortcut is heard, so the observer watches
  // that attribute too. It may not have blurred the control yet when this looks.

  // The element that had focus, kept from `focusin`: by the time a scope is
  // added its opener may already be gone (a menu item, when the menu closes in
  // the same batch as the dialog it opened).
  let lastFocus = null;
  document.addEventListener('focusin', (e) => { lastFocus = e.target; }, true);

  // `data-focus-return="ID"` on a control that opens a scope: focus returns to
  // element ID, not to the control.
  const returnId = (el) => {
    const holder = el && el.closest ? el.closest('[data-focus-return]') : null;
    return holder ? holder.getAttribute('data-focus-return') : null;
  };

  const open = [];            // scopes that are open: { el, opener, retId }
  let justClosed = null;      // the scope that closed since the last check

  const track = (scope) => {
    open.push({ el: scope, opener: lastFocus, retId: returnId(lastFocus) });
  };

  const settle = () => {
    for (let i = open.length - 1; i >= 0; i--) {
      if (!open[i].el.isConnected) justClosed = open.splice(i, 1)[0];
    }
  };

  const returnTarget = (s) => (s.retId ? document.getElementById(s.retId) : s.opener);

  // ── A button of the toolbar that has left (RFC-080 §15.2) ────────────────
  // Above 100 % the toolbar's buttons leave it, whole, as a text size or a window makes room short (`display: none`: no box).
  // Focus is never lost to one that has: it goes to Quick Actions' button, where the command is now found, whether the
  // focused button leaves (below) or focus would return to one that has (`check`, above). A box is what says it: a hidden
  // button has no client rect, and `focus()` on it does nothing.
  const quickActions = () => document.getElementById('toolbar-quick-actions-btn');
  const inToolbar = (el) => !!el && !!el.closest && !!el.closest('.toolbar');
  const hasLeft = (el) => !!el && el.isConnected && inToolbar(el) && el.getClientRects().length === 0;
  const orQuickActions = (el) => (hasLeft(el) ? quickActions() || el : el);

  // The toolbar's button that has the focus, if one has: kept from `focusin`, because a button that leaves while it is
  // focused fires no event that says where focus was.
  let toolbarFocus = null;
  document.addEventListener('focusin', (e) => {
    toolbarFocus = e.target && e.target.matches && e.target.matches('button') && inToolbar(e.target) ? e.target : null;
  }, true);
  // A real move away (the button still has its box) ends it; the loss by `display: none` does not, and where the engine says it
  // (Chromium's `focusout`, with focus on <body>) it is looked at once the event is done: whichever came first, a layout that
  // had not yet taken the button away when the size changed, or the engine's own, focus is not left on the body.
  document.addEventListener('focusout', (e) => {
    if (e.target !== toolbarFocus) return;
    if (!hasLeft(e.target)) toolbarFocus = null;
    else setTimeout(keepPlace, 0);
  }, true);

  const keepPlace = () => {
    const was = toolbarFocus;
    if (!hasLeft(was)) return;
    const active = document.activeElement;
    // Focus went to <body> (Chromium) or still names the button that has no box (WebKit): it is lost. Anywhere else, it is not.
    if (active && active !== document.body && active !== was) return;
    toolbarFocus = null;
    const qa = quickActions();
    if (qa) qa.focus();
  };

  // A button leaving is a box going to nothing, which a resize observer says; the toolbar's own size is watched as well.
  // New buttons (the toolbar drawn again) are watched as they come.
  const sizes = typeof ResizeObserver === 'function' ? new ResizeObserver(keepPlace) : null;
  const watchToolbar = () => {
    const bar = document.querySelector('.toolbar');
    if (!sizes || !bar) return;
    sizes.observe(bar);
    bar.querySelectorAll('button').forEach((b) => sizes.observe(b));
  };

  // Focus left on <body>, one frame after a batch of mutations, and only while
  // this window is the active one. While a `contain` scope is open, focus goes to
  // that scope's first control (§12.3a: an element in it was removed by a
  // re-render). Otherwise the first of (a) where the scope that just closed was
  // opened from, if it is still in the document; (b) the view's primary surface;
  // (c) div.app.
  const check = () => {
    const closed = justClosed;
    justClosed = null;
    const active = document.activeElement;
    if (active && active !== document.body && !active.disabled) return;
    if (!document.hasFocus()) return;
    const scope = topmost();
    if (scope) {
      (firstControl(scope) || scope).focus();
      return;
    }
    const targets = [
      closed && orQuickActions(returnTarget(closed)),
      document.querySelector('[data-focus-primary]'),
      document.querySelector('.app'),
    ];
    for (const target of targets) {
      if (!target || !target.isConnected) continue;
      target.focus();
      if (document.activeElement === target) return;
    }
  };

  let checking = false;
  const scheduleCheck = () => {
    if (checking) return;
    checking = true;
    requestAnimationFrame(() => { checking = false; check(); });
  };

  const adopt = (scope) => { track(scope); enter(scope); };

  // `data-focus-claim`: an element that asks for focus as it appears. Taken at
  // once, so that the restoration below, a frame later, finds focus placed.
  const claim = (el) => {
    const target = el.querySelector('[data-focus-claim-target]');
    if (!target) return;
    target.focus();
    const reveal = target.getAttribute('data-focus-reveal');
    const current = reveal && target.querySelector(reveal);
    if (current) current.scrollIntoView({ block: 'nearest' });
  };

  // `data-focus-take="N"`: an element that asks for focus once for each new N, whether it appears
  // with it or is given it (a row the Map drew again: RFC-090 §16.5).
  let taken = null;
  const take = (el) => {
    const n = el.getAttribute('data-focus-take');
    if (n === null || n === taken) return;
    taken = n;
    el.focus();
  };

  // `data-focus-go="WHERE:N"` (RFC-081 §11.1.4, §12.1): the keyboard goes to a part of the window. The parts are
  // the elements that say `data-focus-area`, so the ones not there (a hidden map, a preview not open) are not in
  // the round. Never while a dialog or Quick Actions is open: they keep the keyboard until they close.
  const AREAS = ['toolbar', 'map', 'writing', 'preview'];
  const areaEl = (name) => {
    const marked = document.querySelector('[data-focus-area="' + name + '"]');
    if (name === 'writing') return marked || document.querySelector('[data-focus-primary]');
    return marked;
  };
  const areaTarget = (name) => {
    const el = areaEl(name);
    if (!el) return null;
    if (el.matches('[data-focus-primary]')) return el;
    return el.querySelector('[data-focus-claim-target]') ||
           el.querySelector('[data-focus-primary]') ||
           firstControl(el) || el;
  };
  const currentArea = () => {
    const active = document.activeElement;
    if (!active) return null;
    for (const name of AREAS) {
      const el = areaEl(name);
      if (el && (el === active || el.contains(active))) return name;
    }
    return null;
  };
  let lastGo = null;
  const go = (el) => {
    const request = el.getAttribute('data-focus-go');
    if (!request || request === lastGo) return;
    lastGo = request;
    const where = request.split(':')[0];
    requestAnimationFrame(() => requestAnimationFrame(() => {
      if (topmost()) return;
      let name = where;
      if (where === 'next' || where === 'previous') {
        const present = AREAS.filter((a) => areaTarget(a));
        if (!present.length) return;
        const at = present.indexOf(currentArea());
        const step = where === 'next' ? 1 : -1;
        name = at < 0
          ? present[where === 'next' ? 0 : present.length - 1]
          : present[(at + step + present.length) % present.length];
      }
      const target = areaTarget(name);
      if (!target) return;
      target.focus();
      const reveal = target.getAttribute('data-focus-reveal');
      const current = reveal && target.querySelector(reveal);
      if (current) current.scrollIntoView({ block: 'nearest' });
    }));
  };

  new MutationObserver((records) => {
    for (const record of records) {
      if (record.attributeName === 'data-focus-go') go(record.target);
      if (record.attributeName === 'data-focus-take') take(record.target);
      for (const node of record.addedNodes) {
        if (node.nodeType !== 1) continue;
        if (node.matches('[data-focus-scope]')) adopt(node);
        node.querySelectorAll('[data-focus-scope]').forEach(adopt);
        if (node.matches('[data-focus-claim]')) claim(node);
        node.querySelectorAll('[data-focus-claim]').forEach(claim);
        if (node.matches('[data-focus-go]')) go(node);
        if (node.matches('[data-focus-take]')) take(node);
        node.querySelectorAll('[data-focus-take]').forEach(take);
      }
    }
    settle();
    watchToolbar();
    keepPlace();
    scheduleCheck();
  }).observe(document.body, {
    childList: true, subtree: true, attributes: true,
    attributeFilter: ['disabled', 'data-focus-take', 'data-focus-go'],
  });
  // What takes buttons away is the text size: the gate the toolbar draws, `data-text-size` on it (anywhere under the body, as the
  // toolbar is drawn again), and the root's size, a `style` the text-size script sets, which changes what a `rem` is. Looked at when
  // either changes, and when the window does (a resize observer says the rest). Layout is forced by the question, so the answer is
  // the new one.
  new MutationObserver(keepPlace).observe(document.body, {
    subtree: true, attributes: true, attributeFilter: ['data-text-size'],
  });
  new MutationObserver(keepPlace).observe(document.documentElement, {
    attributes: true, attributeFilter: ['style'],
  });
  window.addEventListener('resize', keepPlace);

  // The script is installed after the first render, so a scope that is already
  // in the document (a dialog opened at start-up) is never "added" to the
  // observer: enter those too. Launch itself leaves focus on <body>: check it,
  // and again whenever the window gains focus.
  document.querySelectorAll('[data-focus-scope]').forEach(adopt);
  watchToolbar();
  window.addEventListener('focus', scheduleCheck);
  scheduleCheck();

  const ARROWS = ['ArrowLeft', 'ArrowUp', 'ArrowRight', 'ArrowDown', 'Home', 'End'];

  document.addEventListener('keydown', (e) => {
    // IME composition is never interrupted: not by Tab, not by anything.
    if (e.isComposing) return;

    const scope = topmost();
    if (!scope) return;

    // Typing returns to the field. A printable key pressed on a control that is
    // not a text field, in a scope whose first control is one (Quick Actions'
    // input, a dialog's title), moves focus there *without* preventDefault, so
    // the character lands in the field. Space on a button is its activation, not
    // text, and is left alone.
    const printable = e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey;
    if (printable) {
      if (e.key === ' ' && e.target && e.target.tagName === 'BUTTON') return;
      const field = firstControl(scope);
      if (field && isTextInput(field) && !isEditable(e.target)) field.focus();
      return;
    }

    // `key` is not always "Tab" for Shift+Tab: WebKitGTK reports "Unidentified"
    // for Shift+Tab sent through xdotool (observed, WebKitGTK 2.54.2, with
    // `code` "Tab"), so the physical `code` counts too.
    const isTab = e.key === 'Tab' || e.code === 'Tab';
    // Editable fields keep their caret keys: arrows, Home and End move the
    // caret there. Tab is unaffected.
    const caretKey = ARROWS.includes(e.key) && isEditable(e.target);
    if (!isTab && !(ARROWS.includes(e.key) && scope.hasAttribute('data-focus-arrows') && !caretKey)) return;

    // Decided here, synchronously, so the key never reaches Rust or the
    // WebView's own traversal.
    e.preventDefault();
    e.stopPropagation();

    const items = focusables(scope);
    if (!items.length) { scope.focus(); return; }
    const i = items.indexOf(document.activeElement);
    const last = items.length - 1;
    const next = items[i < 0 ? 0 : (i + 1) % items.length];
    const prev = items[i < 0 ? last : (i - 1 + items.length) % items.length];
    if (isTab) { (e.shiftKey ? prev : next).focus(); return; }
    switch (e.key) {
      case 'ArrowLeft': case 'ArrowUp': prev.focus(); break;
      case 'ArrowRight': case 'ArrowDown': next.focus(); break;
      case 'Home': items[0].focus(); break;
      case 'End': items[last].focus(); break;
    }
  }, true);
})()
"#;

/// Where to send the keyboard, and which request it is: the host puts [`AreaRequest::attribute`] on its root as
/// `data-focus-go`, and the focus script acts once for each new request (RFC-081 §12.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AreaRequest {
    wanted: Option<AreaWanted>,
    count: u32,
}

/// What an [`AreaRequest`] asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaWanted {
    /// The toolbar.
    Toolbar,
    /// The Document Map, at its current section.
    Map,
    /// The Writing Area.
    Writing,
    /// The next part of the window, in the order the toolbar, the map, the Writing Area, the preview; and round.
    Next,
    /// The part before it.
    Previous,
}

impl AreaRequest {
    /// The same request, asked again: a new request, so the script acts even if it is the same place.
    pub fn asking(self, wanted: AreaWanted) -> Self {
        AreaRequest {
            wanted: Some(wanted),
            count: self.count.wrapping_add(1),
        }
    }

    /// The value of `data-focus-go`; nothing before the first request.
    pub fn attribute(self) -> Option<String> {
        let wanted = match self.wanted? {
            AreaWanted::Toolbar => "toolbar",
            AreaWanted::Map => "map",
            AreaWanted::Writing => "writing",
            AreaWanted::Next => "next",
            AreaWanted::Previous => "previous",
        };
        Some(format!("{wanted}:{}", self.count))
    }
}

/// Where focus last was, by part of the window (RFC-081 §13 item 4): the host provides it as a context, each part notes
/// itself when focus enters it (`onfocusin`), and Quick Actions reads it **at the moment it opens** to say whose keys
/// are "here". Nothing renders from it: it is read with `peek`, so noting a part costs no render.
#[derive(Clone, Copy)]
pub struct PartFocusLog(pub Signal<Option<Part>>);

/// What a part puts on its root element: `onfocusin: use_focus_in(Part::Map)`. Without a host that keeps the log (a
/// component shown alone) it does nothing.
pub fn use_focus_in(part: Part) -> impl FnMut(Event<FocusData>) + 'static {
    let log = try_use_context::<PartFocusLog>();
    move |_| {
        if let Some(PartFocusLog(mut at)) = log
            && *at.peek() != Some(part)
        {
            at.set(Some(part));
        }
    }
}

/// Installs the focus script, once, when the calling component first renders.
/// The host calls it from its root component.
pub fn use_focus_script() {
    use_hook(|| {
        spawn(async move {
            let _ = document::eval(FOCUS_SCRIPT);
        });
    });
}

#[cfg(test)]
pub(crate) mod tests;
