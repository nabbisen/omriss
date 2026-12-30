"""Check what an engine chord did to the field that has the keyboard, through the page's accessibility tree.

    python3 -I atspi_chord.py omriss ctrl+End     ->  "ok caret 11 of 11 in [entry] 'Edit section text'"
    python3 -I atspi_chord.py --self-test         ->  the rules below, against numbers (no application needed)
    python3 -I atspi_chord.py --is-chord KEY      ->  exit 0 when KEY is one of the three chords, 1 when it is not

RFC-090 §23, decision 2 (0.20.0 item 1). The chords are the three the engine itself acts on, and now and then does
not (RFC-090 §22: the key arrives with Control held and nothing happens):

    ctrl+a      the selection covers the field: from 0 to its length
    ctrl+End    the caret is at the end: its offset is the length
    ctrl+Home   the caret is at the start: its offset is 0

The field is the deepest node that reports the focus (the same rule as `atspi_focused.py`), and it must be an `entry`. Its caret, its length and its
selection are read from the page's own accessibility tree, as `atspi_caret.py` reads them. The effect is looked for for up
to --wait seconds (default 2): a key the engine acts on a moment late is not a key that did nothing. An empty field cannot
show a difference (its caret is at both ends and nothing is selected): it passes, and says so.

Exit status: 0 the chord had its effect (or is not one of the three); 1 it had none, or no field has the keyboard (the
reason is printed, with the chord named); 2 the application is not on the accessibility bus. Read-only. A QA tool.
"""
import sys
import time

def chord_name(key):
    """The chord this xdotool key is, or None: exactly Control and the key, and nothing else held. A capital A is
    Shift+a for X, so `ctrl+A` is not Ctrl+A."""
    parts = key.strip().split("+")
    if len(parts) != 2 or parts[0].lower() not in ("ctrl", "control", "ctrl_l", "control_l"):
        return None
    if parts[1] == "a":
        return "ctrl+a"
    return {"end": "ctrl+End", "home": "ctrl+Home"}.get(parts[1].lower())


def effect(chord, caret, length, selection):
    """None when the chord had its effect, else the reason it did not.

    caret: the caret's offset. length: the text's length. selection: (start, end) of the first selection, or None.
    """
    if length == 0:
        return None
    if chord == "ctrl+a":
        if selection is None:
            return f"nothing is selected (the caret is at {caret} of {length})"
        if selection != (0, length):
            return f"the selection is {selection[0]} to {selection[1]}, not 0 to {length}"
        return None
    if chord == "ctrl+End":
        return None if caret == length else f"the caret is at {caret} of {length}, not at the end"
    if chord == "ctrl+Home":
        return None if caret == 0 else f"the caret is at {caret} of {length}, not at the start"
    return f"{chord} is not a chord this checks"


def self_test():
    cases = [
        # chord, caret, length, selection, effect expected (True) or not
        ("ctrl+a", 11, 11, (0, 11), True),
        ("ctrl+a", 11, 11, None, False),
        ("ctrl+a", 5, 11, (0, 5), False),
        ("ctrl+a", 11, 11, (1, 11), False),
        ("ctrl+a", 11, 11, (0, 10), False),
        ("ctrl+a", 0, 0, None, True),
        ("ctrl+End", 11, 11, None, True),
        ("ctrl+End", 10, 11, None, False),
        ("ctrl+End", 0, 11, None, False),
        ("ctrl+End", 0, 0, None, True),
        ("ctrl+Home", 0, 11, None, True),
        ("ctrl+Home", 1, 11, None, False),
        ("ctrl+Home", 11, 11, None, False),
        ("ctrl+Home", 0, 0, None, True),
    ]
    bad = 0
    for chord, caret, length, selection, want in cases:
        got = effect(chord, caret, length, selection) is None
        if got != want:
            bad += 1
            print(f"FAIL {chord} caret={caret} length={length} selection={selection}: effect {got}, wanted {want}")
    names = {
        "ctrl+a": "ctrl+a", "Ctrl+a": "ctrl+a", "Ctrl+A": None, "ctrl+A": None, "control+a": "ctrl+a", "ctrl+End": "ctrl+End", "CTRL+END": "ctrl+End",
        "ctrl+Home": "ctrl+Home", "ctrl+shift+End": None, "shift+End": None, "End": None, "ctrl+b": None, "a": None,
        "ctrl+alt+a": None, "alt+ctrl+Home": None, "ctrl+Left": None,
    }
    for key, want in names.items():
        if chord_name(key) != want:
            bad += 1
            print(f"FAIL chord_name({key!r}) = {chord_name(key)!r}, wanted {want!r}")
    if effect("ctrl+z", 1, 2, None) is None:
        bad += 1
        print("FAIL a chord it does not check was taken as having its effect")
    print("self-test: %d cases, %d failed" % (len(cases) + len(names) + 1, bad))
    return 1 if bad else 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if len(argv) == 2 and argv[0] == "--is-chord":
        # Exit status only: whether this key is one of the chords that are checked.
        return 0 if chord_name(argv[1]) else 1
    wait = 2.0
    pos = []
    i = 0
    while i < len(argv):
        if argv[i] == "--wait":
            wait = float(argv[i + 1])
            i += 2
        else:
            pos.append(argv[i])
            i += 1
    if len(pos) != 2:
        print("usage: atspi_chord.py APP KEY [--wait SECONDS] | --self-test | --is-chord KEY", file=sys.stderr)
        return 64
    app_name, key = pos
    chord = chord_name(key)
    if chord is None:
        print(f"ok {key} is not one of the chords that are checked")
        return 0

    import gi

    gi.require_version("Atspi", "2.0")
    from gi.repository import Atspi

    Atspi.init()

    def find_app():
        desktop = Atspi.get_desktop(0)
        for n in range(desktop.get_child_count()):
            app = desktop.get_child_at_index(n)
            if app is not None and app_name.lower() in (app.get_name() or "").lower():
                return app
        return None

    def is_focused(node):
        try:
            return "focused" in {s.value_nick for s in node.get_state_set().get_states()}
        except Exception:  # noqa: BLE001
            return False

    def deepest_focused(node):
        """The focused node with no focused descendant."""
        for n in range(node.get_child_count()):
            child = node.get_child_at_index(n)
            if child is None:
                continue
            found = deepest_focused(child)
            if found is not None:
                return found
        return node if is_focused(node) else None

    deadline = time.time() + 10
    app = find_app()
    while app is None and time.time() < deadline:
        time.sleep(0.25)
        app = find_app()
    if app is None:
        print(f"NOT ON THE ACCESSIBILITY BUS: {app_name!r}", file=sys.stderr)
        return 2

    end = time.time() + wait
    last = "no field has the keyboard"
    while True:
        node = deepest_focused(app)
        if node is None:
            last = "no node has the keyboard"
        else:
            label = f"[{node.get_role_name()}] '{node.get_name() or ''}'"
            if node.get_role_name() != "entry":
                # The overview's section, the document, a tree: some of them have a "text" of their own (the whole
                # document's, with a caret), and a chord that "ends" there is no chord that did its work in a field.
                last = f"{label} has the keyboard, and it is not a field"
                if time.time() >= end:
                    break
                time.sleep(0.1)
                continue
            if "Text" not in node.get_interfaces():
                # Only an object that lists the Text interface is asked for its characters (task 034).
                last = f"{label} has no Text interface"
                if time.time() >= end:
                    break
                time.sleep(0.1)
                continue
            try:
                caret = Atspi.Text.get_caret_offset(node)
                length = Atspi.Text.get_character_count(node)
                selection = None
                if Atspi.Text.get_n_selections(node) > 0:
                    r = Atspi.Text.get_selection(node, 0)
                    selection = (r.start_offset, r.end_offset)
            except Exception as e:  # noqa: BLE001
                last = f"{label} has no text to read ({type(e).__name__})"
            else:
                why = effect(chord, caret, length, selection)
                if why is None:
                    what = {"ctrl+a": f"selection {selection[0]} to {selection[1]} of {length}" if selection else "empty",
                            "ctrl+End": f"caret {caret} of {length}", "ctrl+Home": f"caret {caret} of {length}"}[chord]
                    print(f"ok {what} in {label}" + (" (an empty field shows no difference)" if length == 0 else ""))
                    return 0
                last = f"{why}, in {label}"
        if time.time() >= end:
            break
        time.sleep(0.1)
    print(f"{chord} did nothing: {last}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
