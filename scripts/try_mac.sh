#!/bin/bash
# Opens the Mac app on a computer of GitHub, types with it and takes pictures.
# Do not run this on your own Mac: it presses keys and changes a file in TextEdit.
#
#     bash scripts/try_mac.sh Niyeay.app folder-for-pictures
set -uo pipefail

app=$1
pictures=$2
mkdir -p "$pictures"
note="$pictures/note.txt"
printf 'before ' > "$note"

picture() { screencapture -x "$pictures/$1.png"; }
keys() { osascript -e "tell application \"System Events\" to $1"; }
in_front() {
  osascript -e 'tell application "System Events" to name of first process whose frontmost is true'
}

"$app/Contents/MacOS/Niyeay" > "$pictures/niyeay.log" 2>&1 &
niyeay=$!
sleep 12
picture 1-start
kill -0 "$niyeay" || { echo "Niyeay has stopped"; cat "$pictures/niyeay.log"; exit 1; }

open -a TextEdit "$note"
sleep 4
echo "In front before the shortcut: $(in_front)"
keys 'keystroke "k" using {control down, option down}'
sleep 3
echo "In front after the shortcut: $(in_front)"
picture 2-box
keys 'keystroke "soksabay"'
sleep 2
picture 3-typed
keys 'key code 36 using command down' # Enter
sleep 3
echo "In front after inserting: $(in_front)"
picture 4-inserted
keys 'keystroke "s" using command down'
sleep 2
cat "$pictures/niyeay.log"
echo "The note: $(cat "$note")"
kill "$niyeay"
grep -q 'សុខ' "$note"
