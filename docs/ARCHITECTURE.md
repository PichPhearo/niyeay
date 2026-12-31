# Architecture

Niyeay is a modular, offline-first desktop application. Windows 11 is the first target.

## Modules

| Module | Location | Responsibility | Status |
|---|---|---|---|
| Desktop app | `apps/desktop` | React interface and Tauri 2 shell | Typing, floating window and insertion work |
| Transliteration engine | `crates/transliteration` | Candidate search and ranking | Words and sentences work |
| Sentence model | `crates/sentence-model`, `data/sentence-model` | Optional small AI model that reads a whole typed sentence | Works |
| Dictionary | `crates/dictionary`, `data/dictionary` | Khmer text handling, loading and validating word data | Format and checks ready |
| User data | `crates/user-data` | Settings and own words of the user, in SQLite | Works |
| Voice service | `services/voice` | Optional speech-to-text in Python | Works on Windows |

## Dependency direction

```text
React UI -> Tauri commands -> transliteration -> dictionary
                           -> sentence model (optional, helps the engine)
                           -> user data -> dictionary (to check own words)
                           -> voice service (optional, started on request)
```

## Rules

- The transliteration, dictionary and user data crates never depend on Tauri, the interface or an AI model.
- React components contain no transliteration logic. They use typed Tauri commands.
- Tauri commands stay thin: validate the input, call a crate, return the result.
- The voice service is optional and starts only when the user asks for it.
- Typing also works without the sentence model. Only `sentence_model.rs` in the desktop app knows both the model and the engine.
- The user's original Romanized input is always preserved.
- Typing works offline on a CPU-only computer with 8 GB of RAM.

## Transliteration design

Approved, built in stages. See [ADR 2](ADR/0002-dictionary-and-khmer-text.md), [ADR 3](ADR/0003-matching-by-known-spellings.md), [ADR 4](ADR/0004-sentences-and-english-words.md), [ADR 5](ADR/0005-words-typed-in-pieces.md) [ADR 6](ADR/0006-guessed-spellings.md), [ADR 8](ADR/0008-user-data-and-own-words.md), [ADR 9](ADR/0009-remembering-picks.md) and [ADR 11](ADR/0011-khmer-numbers-and-punctuation.md).

- Search a dictionary for words that could match the typed letters, instead of building Khmer letter by letter.
- Choose the words of a sentence together, and keep English words as typed.
- Let a small model that reads the whole sentence help with the choice, if the user wants it. What the user added or picked always wins. See [ADR 15](ADR/0015-sentence-model.md).
- Keep dictionary sources as reviewable text files. See [the data guide](../data/dictionary/README.md).
- Use SQLite only for what belongs to the user: settings, own words and picked words.

Not built yet: the compiled dictionary file.

## Typing screen

- The text lives in a normal text area, so undo, paste and selection work as usual.
- `useTyping.ts` watches the word at the caret and asks the engine for suggestions. `composition.ts` and `sentence.ts` hold the rules without any browser code, with tests.
- After each word, earlier words that the user did not pick may change to fit the sentence.
- The engine loads in the background when the app starts. It remembers the word being typed, so each letter costs one step. If the user types faster than the sentence model reads, only the newest letters wait for it.
- Typed text is never sent anywhere, except in a report that the user writes and sends. Only a word that the user picks instead of the first suggestion is saved, if "Remember my choices" is on. `picks.rs` does that.
- Words from "My Words" are used at once. `own_words.rs` saves them and gives them to the engine.
- "My Words" can be exported and imported as a CSV file (`words_file.rs`). An import never removes or reorders a word of the user. Rust opens the file dialog, so the pages have no access to files.
- The word list is built into the app from `data/dictionary`, in development builds as well. See [ADR 13](ADR/0013-publishable-word-list.md).
- The content security policy allows only the app's own files.

## Voice service

- A separate Python program that turns a recording into Khmer text. See [ADR 7](ADR/0007-voice-model-and-service.md) and [its guide](../services/voice/README.md).
- `src-tauri/src/voice` records and talks to the service. `src/voice` has the button. The recording never reaches the page, only its loudness, which moves the voice wave.
- A short sound, made by the page itself, plays when the microphone really records and when it is off. The model does not take it for speech.
- The microphone stays on for 0.4 seconds after the user ends the recording. Without the first or last tenth of a second, the model wrote two to three times as many wrong characters.
- A click on the microphone starts the recording and, at the same time, the service. The model loads while the user speaks.
- The second click ends the recording. The text goes in at the caret, where the user checks it before inserting it.
- The microphone turns off after two minutes, with Esc, and whenever Niyeay becomes an icon or is hidden. Only the first case keeps the recording.
- They talk over standard input and output, so no network port is open. After five minutes without use the service ends and frees its memory. It also ends when Niyeay does.
- The sound stays in memory and is never saved. Sound and text are never logged.

- The user can choose a microphone on the page "Voice". Its system name is saved with the settings. If it is not connected, Niyeay uses the one of Windows.
- A recording belongs to the window that started it. The typing box and the page "Voice" cannot end or read each other's recording, but a new one ends the old one.

- The talk shortcut, at first Ctrl+Alt+J, opens the typing box and speaks into it from any program. On the page "Voice" the user chooses the keys, and whether to press them twice or to hold them. Rust only says what the keys ask for (`TalkRequest`). `useVoice.ts` knows whether it is recording and decides.
- Letting go before the microphone is on cancels the recording, so it never stays on.

- Voice typing is not part of the Niyeay installer. The page "Voice" downloads it when the user asks, and removes it again. See [ADR 10](ADR/0010-installing-voice-typing.md).
- `parts.rs` lists the files, `download.rs` gets and checks them, `install.rs` unpacks and removes them, and `setup.rs` has the commands for the page.
- The microphone button and the talk shortcut only exist while voice typing is installed.

## Main window

- The main window (`home.html`, `src/home`) has the pages General, Typing, My Words, Voice and About. In the code it is called `home`, because the floating window has the name `main`.
- It opens together with the icon when the user starts Niyeay. When Windows starts Niyeay, which `autostart.rs` marks with `--by-windows`, only the icon and the tray symbol appear. `home_window.rs` then makes the window when it is first opened, so typing alone does not need its memory. Closing it hides it.
- New users see a guide (`src/welcome`) that first asks for the language and then shows the shortcuts they really have. The setting `welcomed` remembers that it was finished or skipped. The page "About" shows it again. Its drawings have the same style as those of the website.
- It has no bar of Windows. `WindowBar.tsx` moves the window and has its buttons, for which `capabilities/home.json` gives the permission.
- The page "Voice" lets the user choose a microphone and try it. The text it shows is not kept.
- Users can report a word that Niyeay writes wrong (`src/report`, `report.rs`), from the page "My Words" and the menu of the icon. The form shows the whole message, and "Send" sends exactly that. See [ADR 19](ADR/0019-reports-of-wrong-words.md).
- `corrections.rs` downloads words that were corrected for everybody once a day, if the setting `use corrections` allows it, and gives them to the engine. Own words and picks win against them. See [ADR 20](ADR/0020-corrected-words-for-everybody.md).
- Links open in the browser of the user. The page only names one of the links in `links.rs`, so it cannot open other addresses.
- The page "About" shows the licenses of Niyeay and of the works in `THIRD_PARTY_NOTICES.md`. Both files are part of the program (`about.rs`).
- `preferences.rs` saves each change and sends it to both windows. Tauri sets the light or dark theme, and `styles.css` follows it.
- `autostart.rs` writes the usual `Run` entry of Windows. Development builds cannot start with Windows, because they need the development server.
- The pages, the typing box and the tray menu are in English or Khmer. `src/language/khmer.ts` has every text with its Khmer one. The English text is the key, so the code stays easy to read and a missing translation does not compile. Rust sends its messages in English, and the pages translate them. A test finds translations of messages that no longer exist. Rust itself only knows the few texts that are not on a page: the tray menu and the file dialogs.
- `updates.rs` looks for a newer version once a day, if the setting `check updates` allows it. The main window then offers it in a notification (`UpdateNotice.tsx`). The floating icon shows a small arrow, and its menu and the tray menu have an item that opens the main window. Only a click installs it. See [ADR 14](ADR/0014-updates.md).
- Settings that need an explanation have a help button (`Help.tsx`) with one or two small films (`home/films`). They are not videos: `Film.tsx` goes through a list of steps and draws each one with the real parts of the typing box, so they look like the app. The suggestions in `words.ts` came from the engine.
- For the shortcut and for inserting text, the main window counts as another program. The user can fill its fields with the typing box.

## Window forms

The floating window has two forms, so the text stays:

- **Icon:** a small button above other programs. Niyeay starts this way. It can be dragged and never takes the focus. A dot shows unfinished text. The right-click menu opens the main window or hides the icon.
- **Box:** a small typing box above or below the icon, towards the middle of the screen. The icon stays visible, and a click on it closes the box. They move together.

The page draws the menu of the icon (`IconMenu.tsx`). The window becomes a box for it, because the menu needs the space and the focus.

Closing the window only hides it. The tray symbol (`tray.rs`) is the place to quit. A click on it opens the main window, and its menu also shows the icon again. Starting Niyeay a second time opens the main window of the running one.

`window_mode.rs` changes the window. The page tells it how large it is really drawn (`set_page_scale`), because the setting "Text size" of Windows can enlarge the page more than the window. Otherwise the box would be cut off. `saved_place.rs` keeps the place of the icon in `window.json`, in the settings folder of the app. If that screen is gone, the icon moves to one that is there.

The icon and the box have the same window size, because Windows cannot resize a window smoothly. `click_area.rs` limits the window to the icon and the open box, so clicks beside them reach the program below. It also stops Windows from painting its title bar behind the see-through page, and keeps this window out of the taskbar and Alt+Tab. Only the main window is there. The page draws the box growing out of the icon and shrinking into it. To shrink, the page first shows the animation and then calls `show_icon`. Without animations in Windows, it changes at once.

The icon and the box have no Windows frame. The page draws their rounded corners and shadow inside a see-through edge of 10 pixels. All colours are in `styles.css`.

## Shortcut and text insertion

- The shortcut, or a click on the icon, opens the box and remembers which window was in front.
- The shortcut in the floating window, Esc without open suggestions, or inserting text shrinks the box to the icon.
- Ctrl+Enter finishes the last word, copies the text and presses Ctrl+V in that window. The box shows its title first.
- Before pasting, Niyeay waits until Enter and the shortcut keys are released, because a held Enter could send a message. It pastes only if the right window is in front.
- The shortcut is Ctrl+Alt+K until the user chooses another. It needs two of Ctrl, Alt and Shift, so that keys such as Ctrl+C keep working. If the new one is taken, the old one stays.
- `shortcuts.rs` registers this shortcut, the one for speaking, which is left out without voice typing, and the one that converts selected text. They can never be the same. Niyeay never sees other keys.
- `insertion.rs` holds the steps. `external_window` has the calls to Windows. Only this module and `click_area.rs` have `unsafe` code.
- The inserted text stays on the clipboard and replaces what was there. If pasting fails, the user can still press Ctrl+V.

`selection.rs` converts the text that is selected in another program, when the user presses Ctrl+Alt+L. It is the only place that reads text from other programs. It copies and converts the text, and shows it in the typing box or pastes it, as the user chose. Then it puts back what was on the clipboard. See [ADR 12](ADR/0012-converting-selected-text.md).

Known limits:

- Windows blocks pasting into programs that run as administrator, and does not report it. The text is still on the clipboard.
- On keyboards with AltGr, AltGr is the same as Ctrl+Alt.
- Windows is supported. The Mac version is a test and cannot update itself. See [ADR 18](ADR/0018-mac-test-version.md).

The logo, an N that ends in a sound wave, is drawn in `NiyeaySymbol.tsx` and, for the program file, the taskbar and the tray, in `src-tauri/icons/icon.svg`. Another design with a Khmer letter is kept in [images](images/) and `NiyeayLogo.tsx`, but not used.

Significant decisions are recorded in [ADR](ADR/).
