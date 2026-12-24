# 12. Converting selected text

- Status: Accepted
- Date: 2026-12-24

## Context

People often type Romanized Khmer directly in a chat or document. To get Khmer they had to open the typing box and type it again. Without an input method of our own, another program only gives and takes text through the clipboard or the keyboard.

Until now Niyeay never read text from other programs.

## Decision

- A third shortcut, Ctrl+Alt+L at first, converts the selection in the program in front. Text is read only then, never by itself, and it is not saved.
- The user chooses what happens with the result. At first it is shown in the typing box, where each changed word can be clicked to choose another one. The other program keeps its selection, so inserting the text replaces it. The other choice is to replace the selection at once.
- Niyeay presses Ctrl+Insert to copy and Ctrl+V to paste. Ctrl+C would stop a running program in a command line. Known command lines are refused, because Khmer text there would be run as a command.
- What was on the clipboard comes back, also pictures and files. After pasting, Niyeay waits one second for this, and leaves the clipboard alone if the user copied something else in the meantime. Nobody tells when a program has finished reading the clipboard. More than 64 MB is not kept.
- Our own text on the clipboard is marked so that it stays out of the clipboard history of Windows.
- `Engine::convert_text` converts the whole text. It keeps English words, numbers, names such as `MP3`, addresses, file names and existing Khmer. One space between two Khmer words disappears, as when typing.
- When the selection is replaced at once, no window opens. The floating icon jumps if it worked, and shakes if nothing was selected or there was nothing to convert.

## Consequences

- One undo in the other program brings the typed letters back.
- When the selection is replaced at once, the first suggestion is used for each word.
- Text that was in the typing box is replaced. Undo brings it back.
- Some letters are words in both languages. In a fully English sentence, a few words can become Khmer.
- The copy made by the other program can still be in the clipboard history.
- Text loses its formatting, for example bold words inside the selection.
- More than 5,000 letters are refused, because they take several seconds.
- It does not work in programs that run as administrator, or that do not know Ctrl+Insert.
