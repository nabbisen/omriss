"""A bare GTK 3 window with a WebKitGTK 4.1 view and a page that makes each form of a live message arrive in turn, 2 s apart (nothing of omriss).

Run by `measure-live-forms.sh`, which listens for what AT-SPI is sent. Each form puts its own words (`FORM-<name>`) in the page, so that an event's
text says which form it is of. A form is a way of making a message appear: into a live region that was there, empty, or as an element that comes
with its words already in it (what the application did in 0.19 for its failed saves).
"""
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import GLib, Gtk, WebKit2  # noqa: E402

PAGE = """<!doctype html><meta charset=utf-8><body>
<h1>Live forms</h1>
<div id=host></div>
<div id=a role=alert></div>
<div id=s role=status></div>
<div id=pa aria-live=assertive aria-atomic=true></div>
<div id=pp aria-live=polite aria-atomic=true></div>
<div id=keep role=status></div>
<div id=k2 role=alert aria-atomic=true>old words</div>
<div id=k3 aria-live=assertive>old</div>
<p id=plain>plain old</p>
<p id=plain2 aria-live=polite>polite p old</p>
<script>
const $ = (id) => document.getElementById(id);
const steps = [
  // already filled, inserted whole: what 0.19 did (a span aria-live=assertive with words and a button, inserted into a section)
  ['filled-span-assertive', () => { const d = document.createElement('div'); const s = document.createElement('span'); s.setAttribute('aria-live','assertive'); s.setAttribute('aria-atomic','true'); s.append('FORM-filled-span-assertive words '); const b = document.createElement('button'); b.textContent='Dismiss'; s.append(b); d.append(s); $('host').append(d); }],
  // already filled, inserted whole, with role=alert
  ['filled-alert', () => { const d = document.createElement('div'); d.setAttribute('role','alert'); d.textContent = 'FORM-filled-alert words'; $('host').append(d); }],
  // a region that was there, empty, role=alert, gets text
  ['empty-alert-textContent', () => { $('a').textContent = 'FORM-empty-alert-textContent words'; }],
  // a region that was there, empty, role=status, gets text
  ['empty-status-textContent', () => { $('s').textContent = 'FORM-empty-status-textContent words'; }],
  // aria-live assertive, empty, gets a span with words
  ['empty-assertive-span', () => { const s = document.createElement('span'); s.textContent = 'FORM-empty-assertive-span words'; $('pa').append(s); }],
  // aria-live polite, empty, gets a span and a button (what the structure notice does)
  ['empty-polite-span-button', () => { const s = document.createElement('span'); s.textContent = 'FORM-empty-polite-span-button words'; const b = document.createElement('button'); b.textContent='Dismiss'; $('pp').append(s, b); }],
  // a text node that was there (empty) gets its data set
  ['textnode-data-status', () => { $('keep').firstChild.data = 'FORM-textnode-data-status words'; }],
  ['textnode-data-status-2', () => { $('keep').firstChild.data = 'FORM-textnode-data-status-2 words'; }],
  ['textnode-data-alert-nonempty', () => { $('k2').firstChild.data = 'FORM-textnode-data-alert-nonempty words'; }],
  ['textnode-data-assertive-nonempty', () => { $('k3').firstChild.data = 'FORM-textnode-data-assertive-nonempty words'; }],
  ['plain-data', () => { $('plain').firstChild.data = 'FORM-plain-data words'; }],
  ['plain-textContent', () => { $('plain').textContent = 'FORM-plain-textContent words'; }],
  ['polite-p-data', () => { $('plain2').firstChild.data = 'FORM-polite-p-data words'; }],
  ['replace-children-assertive', () => { $('k3').replaceChildren(document.createTextNode('FORM-replace-children-assertive words')); }],
  // the alert text is replaced by other words (a second message)
  ['empty-alert-second', () => { $('a').textContent = 'FORM-empty-alert-second words'; }],
];
$('keep').append(document.createTextNode(''));
let i = 0;
setTimeout(() => setInterval(() => { if (i < steps.length) { document.title = 'step ' + steps[i][0]; steps[i][1](); i++; } }, 2000), START_MS);
</script>"""

window = Gtk.Window(title="Live forms")
view = WebKit2.WebView()
if len(sys.argv) > 3:
    # A WebKit feature of this name, switched on (WebKitGTK 2.42 and later): what the engine sends with it.
    settings = view.get_settings()
    features = WebKit2.Settings.get_all_features()
    for i in range(features.get_length()):
        feature = features.get(i)
        if feature.get_identifier() == sys.argv[3]:
            settings.set_feature_enabled(feature, True)
            print("feature on:", sys.argv[3], flush=True)
START_MS = int(sys.argv[2]) if len(sys.argv) > 2 else 6000   # when the first form arrives, from the page's load
view.load_html(PAGE.replace("START_MS", str(START_MS)), None)
window.add(view)
window.set_default_size(700, 450)
window.connect("destroy", Gtk.main_quit)
window.show_all()
GLib.timeout_add_seconds(int(sys.argv[1]) if len(sys.argv) > 1 else 30, Gtk.main_quit)
Gtk.main()
