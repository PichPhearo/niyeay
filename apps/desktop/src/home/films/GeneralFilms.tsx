import { useTexts } from "../../language/LanguageProvider";
import type { Text } from "../../language/texts";
import { DESKTOP, Desktop } from "./Desktop";
import type { DesktopScene } from "./Desktop";
import { Film } from "./Film";
import type { Step } from "./steps";

type DesktopStep = Step<DesktopScene>;

const draw = (scene: DesktopScene) => <Desktop scene={scene} />;

const STARTUP: DesktopStep[] = [
  { milliseconds: 1800, chat: null, icon: "none", note: "Windows starts…" },
  { milliseconds: 2800, icon: "still", note: null },
];

export function StartupFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Ready after you sign in")}
      text={t("The icon appears by itself. You do not have to open Niyeay.")}
      first={DESKTOP}
      steps={STARTUP}
      still={1}
    >
      {draw}
    </Film>
  );
}

const THEMES: Text[] = ["System", "Light", "Dark"];
const theme = (chosen: Text): Partial<DesktopScene> => ({
  choice: { options: THEMES, chosen },
});
const THEME: DesktopStep[] = [
  {
    milliseconds: 1000,
    box: { words: ["ខ្ញុំ"] },
    theme: "light",
    ...theme("Light"),
    mouse: { on: '[data-option="Light"]' },
  },
  { milliseconds: 800, mouse: { on: '[data-option="Dark"]' } },
  { milliseconds: 200, isClick: true },
  { milliseconds: 1800, theme: "dark", ...theme("Dark") },
  { milliseconds: 800, mouse: { on: '[data-option="Light"]' } },
  { milliseconds: 200, isClick: true },
  { milliseconds: 1500, theme: "light", ...theme("Light") },
];

export function ThemeFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Colours of Niyeay")}
      text={t("Light or dark, for all its windows. System changes together with Windows.")}
      first={DESKTOP}
      steps={THEME}
      still={3}
    >
      {draw}
    </Film>
  );
}

const MICROPHONE = { on: '[data-spot="microphone"]' };
const SOUNDS: DesktopStep[] = [
  { milliseconds: 900, box: { words: [] }, mouse: MICROPHONE },
  { milliseconds: 200, isClick: true },
  { milliseconds: 1900, box: { words: [], voice: "listening" }, note: "♪ Speak now" },
  { milliseconds: 200, isClick: true },
  { milliseconds: 1500, box: { words: [], voice: "writing" }, note: "♪ Finished" },
  { milliseconds: 1500, box: { words: ["ខ្ញុំទៅផ្សារ"] }, note: null },
];

export function SoundsFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Hear when to speak")}
      text={t("One short sound when Niyeay starts to listen, and another when it stops.")}
      first={DESKTOP}
      steps={SOUNDS}
      still={2}
    >
      {draw}
    </Film>
  );
}
