<div align="center">

<img src="apps/desktop/src-tauri/icons/128x128@2x.png" alt="Niyeay logo" width="110">

# Niyeay

**Type Khmer with Latin letters or your voice, in any app on Windows or a Mac.**

**[Website](https://niyeay.pichphearo.dev/)** · Works offline · Free and open source · [ភាសាខ្មែរ](#khmer)

<img src="docs/images/typing-box.png" alt="The typing box. “knhom tv” is already ខ្ញុំទៅ, and “psar” shows Khmer suggestions, first ផ្សារ." width="420">

</div>

Many people type Khmer in chats with Latin letters, like `knhom tv psar`. Niyeay turns that into ខ្ញុំទៅផ្សារ while you type. There is no keyboard layout to learn. You can [try it in your browser](https://niyeay.pichphearo.dev/#try) before you install anything.

**[Download Niyeay](https://github.com/PichPhearo/niyeay/releases/latest)** for Windows 11 (about 11 MB), or as a test version for Macs with an Apple chip (about 12 MB)

> [!NOTE]
> This is an early version. If something does not work, please [tell us](https://github.com/PichPhearo/niyeay/issues).

## What it can do

- **Type the way you chat.** Niyeay knows 26,587 Khmer words and accepts different spellings of the same word. A small AI model inside the app reads the whole sentence, and English words stay English. It works offline on a normal processor, and you can turn it off.
- **Use it in any app.** Press a shortcut, type, and Niyeay puts the Khmer text into the app you were using.
- **Convert what you already typed.** Select the Latin letters in a chat or document and press a shortcut.
- **Speak Khmer.** Voice typing is optional. It needs one download of about 424 MB and then works offline on a normal processor.
- **Teach it your words.** Add names, short forms and your own spellings. Niyeay also remembers which suggestion you pick.
- **Khmer or English menus**, light and dark colours, and Khmer or Western numbers.

<img src="docs/images/typing-page.png" alt="The Typing page with shortcuts, conversion, numbers and remembered choices" width="720">

## Install it

### Windows

1. Download the file that ends with `setup.exe` from the [releases](https://github.com/PichPhearo/niyeay/releases).
2. Open it. No administrator password is needed.
3. Windows may show "Windows protected your PC", because the file is not signed yet. Check that you downloaded it from this page, then choose **More info** and **Run anyway**.
4. Look for the Niyeay icon on your screen, or press `Ctrl+Alt+K`.

To remove Niyeay, open the installed apps in the Windows settings.

### Mac (test version)

1. Download the file that ends with `mac-arm64.zip` from the [releases](https://github.com/PichPhearo/niyeay/releases) with Safari or Chrome. Open it and drag Niyeay into Applications.
2. Open Niyeay. macOS shows a warning, because the app is not signed by Apple. Check that you downloaded it from this page, then choose **Done**. Open System Settings > Privacy & Security, scroll down and choose **Open Anyway**.
3. In Niyeay, on the page General, choose **Open the system settings** and turn on Niyeay in the list. Without that, macOS does not let it put text into other apps.

The Mac version does not update by itself yet. After you install a newer one, do step 3 again.

## How to use it

| Keys | What they do |
|---|---|
| `Ctrl+Alt+K` | Open the typing box |
| `Space` | Take the first suggestion |
| `1` to `6` | Take that suggestion |
| `Ctrl+Enter` | Put the text into the app you were using |
| `Ctrl+Alt+J` | Speak |
| `Ctrl+Alt+L` | Convert the selected text |
| `Esc` | Close the suggestions, then the box |

On a Mac, press `Control+Option` instead of `Ctrl+Alt`, and `Cmd+Enter` to put the text into the app.

You can change the three `Ctrl+Alt` shortcuts in the settings. Click a converted word to choose another one.

## Your privacy

- What you type and say stays on your computer. Niyeay has no account.
- Recordings are never saved.
- You can report a wrong word. Niyeay first shows the whole message, and only sends it when you click “Send”. It goes through our website to the Telegram of the makers of Niyeay, without your name. The website saves only the corrected word, if we accept it.
- The internet is used only when you download voice typing, open a link, report a word, or update Niyeay. Once a day, Niyeay asks GitHub for the newest version number (only on Windows), and gets the words that were corrected for everyone from our website. Nothing you type is sent. You can turn off both in the settings.

## What you need

- Windows 11 on a 64-bit Intel or AMD processor, or a Mac with an Apple chip (M1 or newer) and macOS 13.3 or newer.
- Voice typing on a Mac needs macOS 14. A graphics card is not needed.

## Build it yourself

You need [Rust](https://rustup.rs) with the Visual Studio C++ build tools (on a Mac, the Xcode command line tools), and [Node.js](https://nodejs.org) 22.12 or later.

```powershell
cd apps/desktop
npm ci
npm run tauri dev
```

[Run and stop Niyeay](docs/RUNNING.md) helps if something does not start. [Make a release](docs/RELEASING.md) explains how to build the setup file.

## Help us

Khmer speakers can help the most, even without programming. Most of the word list has not been checked by a person yet, so wrong or missing words are likely.

- Report a wrong word: right-click the icon of Niyeay and choose “Report a wrong word”
- [Correct or add words](data/dictionary/README.md)
- [Improve the Khmer texts of the app](apps/desktop/src/language/khmer.ts)
- [Contribute code](docs/CONTRIBUTING.md), and read the [architecture](docs/ARCHITECTURE.md) and the [roadmap](docs/ROADMAP.md) first

## Thanks

Niyeay is built on the open work of others:

- Spellings by [Chrea Chanchhunneng](https://github.com/Chhunneng/khmer-text-transliteration)
- The sentence model, word counts and chat spellings by [Samdei Type](https://github.com/Samdei-Labs/samdei-type)
- Khmer words from [ICU](https://github.com/unicode-org/icu) by the Unicode Consortium
- The voice model [Krama Khmer ASR](https://huggingface.co/Nukthean/krama-asr-khmer-onnx) by Nukthean

[All notices](THIRD_PARTY_NOTICES.md) and [libraries](THIRD_PARTY_LIBRARIES.md)

## License

[Apache License 2.0](LICENSE)

---

<a name="khmer"></a>

## ភាសាខ្មែរ

**វាយអក្សរខ្មែរដោយប្រើអក្សរឡាតាំង ឬសំឡេងរបស់អ្នក ក្នុងកម្មវិធីណាក៏បាន លើ Windows ឬ Mac។**

អ្នកវាយ `knhom tv psar` ហើយ Niyeay សរសេរ ខ្ញុំទៅផ្សារ។ អ្នកមិនចាំបាច់រៀនក្ដារចុចខ្មែរទេ។ អ្នកអាច[សាកល្បងលើ website](https://niyeay.pichphearo.dev/km/#try) មុនពេលដំឡើង។

- **វាយដូចពេលឆាត។** Niyeay ស្គាល់ពាក្យខ្មែរ 26,587 ពាក្យ ហើយទុកពាក្យអង់គ្លេសនៅដដែល។
- **ប្រើក្នុងកម្មវិធីណាក៏បាន។** ចុច `Ctrl+Alt+K` វាយអក្សរ រួចចុច `Ctrl+Enter` ដើម្បីបញ្ចូលអត្ថបទ។
- **ប្ដូរអត្ថបទដែលបានវាយរួច។** ជ្រើសអត្ថបទ រួចចុច `Ctrl+Alt+L`។
- **និយាយជំនួសការវាយ។** ចុច `Ctrl+Alt+J` ហើយនិយាយភាសាខ្មែរ។ ត្រូវទាញយកម្ដង ទំហំប្រហែល 424 MB។
- **ដំណើរការដោយមិនប្រើអ៊ីនធឺណិត។** អ្វីដែលអ្នកវាយ និងនិយាយ មិនចេញពីកុំព្យូទ័ររបស់អ្នកទេ។

**[ទាញយក Niyeay សម្រាប់ Windows 11](https://github.com/PichPhearo/niyeay/releases)** ហើយបើកឯកសារ `setup.exe`។ បើ Windows បង្ហាញ "Windows protected your PC" សូមចុច **More info** រួចចុច **Run anyway**។

សម្រាប់ Mac ដែលមាន Apple chip (M1 ឡើងទៅ) មានកំណែសាកល្បងដែរ។ សូមមើល[របៀបដំឡើងលើ Mac](#mac-test-version)។

នេះជាកំណែដំបូង។ បើអ្នកឃើញពាក្យខុស ឬខ្វះ សូម[ជួយកែ](data/dictionary/README.md)។
