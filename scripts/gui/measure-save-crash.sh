#!/usr/bin/env bash
# Task 033, item 5: what does a process that dies in the middle of a save leave beside the document? A measurement: it reports, and judges nothing.
#
#     bash scripts/gui/measure-save-crash.sh
#
# omriss saves by writing a temporary file in the document's own folder, flushing it, and renaming it over the document (RFC-093,
# crates/app/src/file/durable_write.rs). A process killed after the write and before the rename leaves that file. To stop the process at
# exactly that point, with no timing to guess, the run preloads a small library (built here, with gcc) that holds the rename of such a file
# for thirty seconds, and says that it holds it. The run then kills the process with SIGKILL, as a crash does, and lists the folder.
# Then the application is started again on the same document, one more edit is saved, and the folder is listed again.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
command -v gcc >/dev/null 2>&1 || gui_abort "gcc is needed to build the preload library"
gui_init
W="$OMRISS_GUI_WORK/save-crash"
rm -rf "$W"; mkdir -p "$W/folder"
REAL=$OMRISS_BIN

cat > "$W/hold.c" <<'C'
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
/* Holds the rename of omriss's temporary file (".NAME.omriss-SUFFIX.tmp") and says so, in the file named by HOLD_MARK. */
int rename(const char *from, const char *to) {
  static int (*real)(const char *, const char *);
  if (!real) real = dlsym(RTLD_NEXT, "rename");
  if (strstr(from, ".omriss-") && strstr(from, ".tmp") && getenv("HOLD_MARK")) {
    FILE *f = fopen(getenv("HOLD_MARK"), "w");
    if (f) { fprintf(f, "%s\n%s\n", from, to); fclose(f); }
    sleep(30);
  }
  return real(from, to);
}
C
gcc -shared -fPIC -O1 -o "$W/hold.so" "$W/hold.c" -ldl || gui_abort "the preload library did not build"
cat > "$W/omriss-held" <<SH
#!/bin/sh
exec env LD_PRELOAD="$W/hold.so" HOLD_MARK="$W/held" "$REAL" "\$@"
SH
chmod +x "$W/omriss-held"

doc="$W/folder/notes.md"
printf '# Notes\n\nthe first line of the document\n' > "$doc"
listing() { ls -la --time-style=+ "$W/folder" | tail -n +2 | sed 's/^/    /'; }
edit_and_save() { # types one letter where the caret is, saves, and says whether the document changed
  gui_wait_until "the editor is there" gui_tree_has "[entry] 'Edit section text"
  gui_focus_node entry 'Edit section text'; sleep 0.3
  gui__xtype "$GUI_X_WINDOW" "x"; sleep 0.3
  gui_key ctrl+s
}

echo "== 1. the document before: sha $(gui_sha "$doc" | cut -c1-12)"; listing

echo "== 2. a save, held between the temporary file's write and the rename"
OMRISS_BIN="$W/omriss-held"
gui_launch "$doc"
edit_and_save
gui_wait_until "the rename is held" test -s "$W/held"
echo "    held: from=$(sed -n 1p "$W/held" | sed "s|$W/folder/||")  to=$(sed -n 2p "$W/held" | sed "s|$W/folder/||")"
echo "    while held, the folder:"; listing
temp=$(sed -n 1p "$W/held")
echo "    the temporary file: $(wc -c <"$temp") bytes, begins: $(head -c 40 "$temp" | tr '\n' '|')"
echo "    the document: $(wc -c <"$doc") bytes, begins: $(head -c 40 "$doc" | tr '\n' '|')  (sha $(gui_sha "$doc" | cut -c1-12))"
kill -9 "$GUI_PID"
gui_wait_until "the process is gone" gui__no_process
echo "== 3. after SIGKILL, the folder:"; listing
echo "    the document: sha $(gui_sha "$doc" | cut -c1-12), $(wc -c <"$doc") bytes, begins: $(head -c 40 "$doc" | tr '\n' '|')"
leftover=$(ls -A "$W/folder" | grep -c '\.omriss-.*\.tmp$' || true)
hidden=$(ls -A "$W/folder" | grep '\.omriss-.*\.tmp$' | grep -c '^\.' || true)
echo "    temporary files left: $leftover (hidden, name begins with a dot: $hidden)"
GUI__STARTED=""   # the kill is on purpose: it is not a core dump to be looked for
gui__stop_ours

echo "== 4. the application again on the same document, one edit saved without a hold"
OMRISS_BIN=$REAL
rm -f "$W/held"
gui_launch "$doc"
was=$(gui_sha "$doc")
edit_and_save
saved() { [ "$(gui_sha "$doc")" != "$was" ]; }
gui_wait_until "the save is done" saved
sleep 1
echo "    the document: $(sed -n 1,3p "$doc" | tr '\n' '|')"
echo "    the folder:"; listing
echo "    temporary files left: $(ls -A "$W/folder" | grep -c '\.omriss-.*\.tmp$' || true)"
gui_quit
echo "== 5. after the application is closed normally, the folder:"; listing
echo "    temporary files left: $(ls -A "$W/folder" | grep -c '\.omriss-.*\.tmp$' || true)"
