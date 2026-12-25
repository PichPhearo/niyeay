import { useTexts } from "../../language/LanguageProvider";
import { DESKTOP, Desktop } from "./Desktop";
import type { DesktopScene } from "./Desktop";
import { Film } from "./Film";
import { together } from "./steps";
import type { Step } from "./steps";
import {
  DER,
  DER_AGAIN,
  KHMER_NUMBERS,
  KNHOM,
  LATIN_NUMBERS,
  NUK_ALONE,
  NUK_READ,
  TOV,
} from "./words";

type DesktopStep = Step<DesktopScene>;

const draw = (scene: DesktopScene) => <Desktop scene={scene} />;
const INSERT = { on: '[data-spot="insert"]' };

/** The shortcut appears, and is pressed and let go. */
function press(keys: string): DesktopStep[] {
  return [
    { milliseconds: 700, keys, areKeysDown: false },
    { milliseconds: 350, areKeysDown: true },
  ];
}

/** The box closes and the text is in the chat. */
function insert(chat: string): DesktopStep[] {
  return [
    { milliseconds: 900, mouse: INSERT },
    { milliseconds: 200, isClick: true },
    { milliseconds: 2200, box: null, isSelected: false, chat, icon: "jumps" },
  ];
}

function typing(shortcut: string): DesktopStep[] {
  return [
    { milliseconds: 600 },
    ...press(shortcut),
    { milliseconds: 700, keys: null, box: { words: [] } },
    ...KNHOM.map(({ typed, suggestions }) => ({
      milliseconds: typed === "knhom" ? 1100 : 260,
      box: { words: [typed], suggestions },
    })),
    ...press("Space"),
    { milliseconds: 700, keys: null, box: { words: ["ខ្ញុំ"] } },
    ...insert("ខ្ញុំ"),
  ];
}

export function TypingFilm({ shortcut }: { shortcut: string }) {
  const { t } = useTexts();
  return (
    <Film
      title={t("Type without leaving your app")}
      text={t("Type with Latin letters. Space takes the first word, and the round button inserts the text.")}
      first={DESKTOP}
      steps={typing(shortcut)}
      still={8}
    >
      {draw}
    </Film>
  );
}

const TYPED = "knhom tov psar";
const TO_MARKET = "ខ្ញុំទៅផ្សារ";
const AT_MARKET = "ខ្ញុំនៅផ្សារ";

/** The mouse selects the text in the chat, and then the shortcut is pressed. */
function selectAndPress(shortcut: string): DesktopStep[] {
  const text = { on: '[data-spot="chat"]', isText: true };
  return [
    { milliseconds: 1000, chat: TYPED, mouse: { ...text, edge: "start" } },
    { milliseconds: 900, isSelected: true, mouse: { ...text, edge: "end" } },
    ...press(shortcut),
  ];
}

function showInBox(shortcut: string): DesktopStep[] {
  const word = { on: '[data-word="1"]', isText: true };
  return [
    ...selectAndPress(shortcut),
    { milliseconds: 1000, keys: null, box: { words: ["ខ្ញុំ", "ទៅ", "ផ្សារ"] } },
    { milliseconds: 800, mouse: word },
    { milliseconds: 200, isClick: true },
    { milliseconds: 900, box: { words: ["ខ្ញុំ", "ទៅ", "ផ្សារ"], caretAfter: 1, suggestions: TOV } },
    { milliseconds: 800, mouse: { on: '[role="option"]:nth-child(2)' } },
    { milliseconds: 200, isClick: true },
    { milliseconds: 700, box: { words: ["ខ្ញុំ", "នៅ", "ផ្សារ"], caretAfter: 1 } },
    ...insert(AT_MARKET),
  ];
}

function replaceAtOnce(shortcut: string): DesktopStep[] {
  return [
    ...selectAndPress(shortcut),
    { milliseconds: 3000, keys: null, isSelected: false, chat: TO_MARKET, icon: "jumps" },
  ];
}

export function ConvertedTextFilms({ shortcut }: { shortcut: string }) {
  const { t } = useTexts();
  const [inBox, atOnce] = together(showInBox(shortcut), replaceAtOnce(shortcut));
  return (
    <>
      <Film
        title={t("Show in box")}
        text={t("Check the text first. Click a word to pick another one, then insert it.")}
        first={DESKTOP}
        steps={inBox}
        still={7}
      >
        {draw}
      </Film>
      <Film
        title={t("Replace")}
        text={t("Faster. It changes at once, with the first suggestion for each word.")}
        first={DESKTOP}
        steps={atOnce}
        still={4}
      >
        {draw}
      </Film>
    </>
  );
}

function selected(shortcut: string, inBox: boolean): DesktopStep[] {
  return inBox
    ? [
        ...selectAndPress(shortcut),
        { milliseconds: 1000, keys: null, box: { words: [TO_MARKET] } },
        ...insert(TO_MARKET),
      ]
    : replaceAtOnce(shortcut);
}

function notSelected(shortcut: string): DesktopStep[] {
  return [
    { milliseconds: 1200, chat: TYPED },
    ...press(shortcut),
    { milliseconds: 2200, keys: null, icon: "shakes" },
  ];
}

/** `inBox` is what the user chose for converted text. */
export function ConvertFilms({ shortcut, inBox }: { shortcut: string; inBox: boolean }) {
  const { t } = useTexts();
  const [works, fails] = together(selected(shortcut, inBox), notSelected(shortcut));
  return (
    <>
      <Film
        title={t("First select the text")}
        text={t("Then press the keys. The icon jumps when the Khmer text is in your app.")}
        first={DESKTOP}
        steps={works}
        still={4}
      >
        {draw}
      </Film>
      <Film
        title={t("Nothing is selected")}
        text={t("The icon shakes, and your text stays as it is.")}
        first={DESKTOP}
        steps={fails}
        still={2}
      >
        {draw}
      </Film>
    </>
  );
}

function numbers(isKhmer: boolean): DesktopStep[] {
  const suggestions = isKhmer ? KHMER_NUMBERS : LATIN_NUMBERS;
  return [
    { milliseconds: 900, box: { words: [] } },
    { milliseconds: 1800, box: { words: ["25"], suggestions } },
    ...press("Space"),
    { milliseconds: 2000, keys: null, box: { words: [isKhmer ? "២៥" : "25"] } },
  ];
}
const NUMBERS = { latin: numbers(false), khmer: numbers(true) };

export function NumbersFilms() {
  const { t } = useTexts();
  return (
    <>
      <Film
        title="123"
        text={t("Numbers stay as you type them. ២៥ is the next suggestion.")}
        first={DESKTOP}
        steps={NUMBERS.latin}
        still={1}
      >
        {draw}
      </Film>
      <Film
        title="១២៣"
        text={t("Numbers become Khmer. 25 is the next suggestion.")}
        first={DESKTOP}
        steps={NUMBERS.khmer}
        still={1}
      >
        {draw}
      </Film>
    </>
  );
}

function sentence(isRead: boolean): DesktopStep[] {
  const suggestions = isRead ? NUK_READ : NUK_ALONE;
  return [
    { milliseconds: 900, box: { words: ["ខ្ញុំ"] } },
    { milliseconds: 1800, box: { words: ["ខ្ញុំ", "nuk"], suggestions } },
    ...press("Space"),
    { milliseconds: 2000, keys: null, box: { words: ["ខ្ញុំ", isRead ? "នឹក" : "អ្នក"] } },
  ];
}
const SENTENCE = { read: sentence(true), alone: sentence(false) };

export function SentenceFilms() {
  const { t } = useTexts();
  return (
    <>
      <Film
        title={t("On")}
        text={t("After knhom, nuk becomes នឹក.")}
        first={DESKTOP}
        steps={SENTENCE.read}
        still={1}
      >
        {draw}
      </Film>
      <Film
        title={t("Off")}
        text={t("nuk becomes អ្នក. You can still pick នឹក from the list.")}
        first={DESKTOP}
        steps={SENTENCE.alone}
        still={1}
      >
        {draw}
      </Film>
    </>
  );
}

const [FIRST_TIME, NEXT_TIME] = together<DesktopScene, DesktopScene>(
  [
    { milliseconds: 1400, box: { words: ["der"], suggestions: DER } },
    { milliseconds: 900, mouse: { on: '[role="option"]:nth-child(2)' } },
    { milliseconds: 200, isClick: true },
    { milliseconds: 2400, box: { words: ["ដើរ"] } },
  ],
  [
    { milliseconds: 2500, box: { words: ["der"], suggestions: DER_AGAIN } },
    ...press("Space"),
    { milliseconds: 1400, keys: null, box: { words: ["ដើរ"] } },
  ],
);

export function RememberFilms() {
  const { t } = useTexts();
  return (
    <>
      <Film
        title={t("The first time")}
        text={t("You type der and pick ដើរ, the second suggestion.")}
        first={DESKTOP}
        steps={FIRST_TIME}
        still={1}
      >
        {draw}
      </Film>
      <Film
        title={t("The next time")}
        text={t("Now ដើរ comes first, so Space is enough.")}
        first={DESKTOP}
        steps={NEXT_TIME}
        still={0}
      >
        {draw}
      </Film>
    </>
  );
}
