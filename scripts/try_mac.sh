#!/bin/bash
# Opens the Mac app on a computer of GitHub, types with it and takes pictures.
# Do not run this on your own Mac: it presses keys, moves the mouse and uses TextEdit.
#
#     bash scripts/try_mac.sh Niyeay.app folder-for-pictures
set -uo pipefail

app=$1
pictures=$2
mkdir -p "$pictures"
note="$pictures/note.txt"
printf 'end' > "$note"
# Where the icon is at first, on the screen of 1024x768.
icon="986 667"
failed=0

picture() { screencapture -x "$pictures/$1.png"; }
# A question of macOS must not stop everything.
limit() { perl -e 'alarm 15; exec @ARGV' "$@"; }
keys() { limit osascript -e "tell application \"System Events\" to $1"; }
mouse() { limit osascript -l JavaScript "$(dirname "$0")/try_mac_mouse.js" "$@"; }

shortcut() { keys 'keystroke "k" using {control down, option down}'; sleep 2; }
insert_bong() {
  keys 'keystroke "bong"'
  sleep 1.2
  keys 'key code 36 using command down' # Enter
  sleep 2.5
}
# Saves the note and compares it with what it should be.
expect() {
  keys 'keystroke "s" using command down'
  sleep 1.5
  # Niyeay may put a character without width between two words.
  local text
  text=$(perl -CSD -pe 's/\x{200B}| //g' "$note")
  if [ "$text" = "$2" ]; then echo "ok: $1"; else echo "FAILED: $1: $text"; failed=1; fi
}

"$app/Contents/MacOS/Niyeay" > "$pictures/niyeay.log" 2>&1 &
niyeay=$!
sleep 12
picture 1-start

open -a TextEdit "$note"
sleep 4
shortcut
picture 2-shortcut
insert_bong
expect "the shortcut" "បងend"

mouse click $icon
sleep 1.5
picture 3-click
insert_bong
expect "a click on the icon" "បងបងend"

mouse drag $icon 300 400
sleep 1.5
shortcut
picture 4-dragged
insert_bong
expect "the shortcut after moving the icon" "បងបងបងend"
mouse drag 300 400 $icon
sleep 1.5

keys 'keystroke "f" using {control down, command down}'
sleep 4
shortcut
picture 5-full-screen
insert_bong
expect "a program in full screen" "បងបងបងបងend"

shortcut
keys 'key code 53' # Esc
sleep 1.5
keys 'keystroke "x"'
expect "typing after Esc" "បងបងបងបងxend"

# Converts all text of the note. What was copied before must come back.
printf 'mine' | pbcopy
convert() {
  keys 'keystroke "a" using command down'
  sleep 0.5
  keys 'keystroke "l" using {control down, option down}'
  sleep 3
}
keys 'key code 51' # Delete
keys 'keystroke "a" using command down'
keys 'keystroke "knhom tov salarien"'
sleep 1
convert
picture 6-convert
[ "$(pbpaste)" = "mine" ] && echo "ok: the clipboard" || { echo "FAILED: the clipboard: $(pbpaste)"; failed=1; }
keys 'key code 36 using command down' # Enter
sleep 2.5
picture 7-converted
expect "converting selected text" "ខ្ញុំទៅសាលារៀន"

kill -0 "$niyeay" || { echo "FAILED: Niyeay has stopped"; failed=1; }
cat "$pictures/niyeay.log"
kill "$niyeay"
exit $failed
