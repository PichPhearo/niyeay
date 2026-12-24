import { useTexts } from "../../language/LanguageProvider";
import type { Text } from "../../language/texts";
import { VoiceButton } from "../../voice/VoiceButton";
import { DESKTOP, Desktop, Speech } from "./Desktop";
import type { DesktopScene } from "./Desktop";
import { Film } from "./Film";
import { together } from "./steps";
import type { Step } from "./steps";

const SPOKEN = "ខ្ញុំទៅផ្សារ";
const nothing = () => undefined;

const draw = (scene: DesktopScene) => <Desktop scene={scene} />;

/** Speaking with the shortcut, up to the text in the box. */
function talk(shortcut: string, isHeld: boolean): Step<DesktopScene>[] {
  const down = { keys: shortcut, areKeysDown: true };
  const listening = { words: [], voice: isHeld ? ("held" as const) : ("listening" as const) };
  const speaking: Step<DesktopScene>[] = isHeld
    ? [{ milliseconds: 2600, ...down, box: listening }]
    : [
        { milliseconds: 2100, areKeysDown: false, box: listening },
        { milliseconds: 350, ...down },
      ];
  return [
    { milliseconds: 900, keys: shortcut },
    { milliseconds: 350, ...down },
    ...speaking,
    { milliseconds: 900, areKeysDown: false, box: { words: [], voice: "writing" } },
    { milliseconds: 2200, keys: null, box: { words: [SPOKEN] } },
  ];
}

/** `isHeld` is what the user chose for the shortcut. */
export function TalkFilm({ shortcut, isHeld }: { shortcut: string; isHeld: boolean }) {
  const { t } = useTexts();
  return (
    <Film
      title={t("Speak from any app")}
      text={t("The box opens and listens. Your words appear as Khmer text that you can still change.")}
      first={DESKTOP}
      steps={talk(shortcut, isHeld)}
      still={2}
    >
      {draw}
    </Film>
  );
}

export function WaysToTalkFilms({ shortcut }: { shortcut: string }) {
  const { t } = useTexts();
  const [press, hold] = together(talk(shortcut, false), talk(shortcut, true));
  return (
    <>
      <Film
        title={t("Press to talk")}
        text={t("Press once and speak. Press again when you have finished.")}
        first={DESKTOP}
        steps={press}
        still={2}
      >
        {draw}
      </Film>
      <Film
        title={t("Hold to talk")}
        text={t("Keep the keys down while you speak. Let go when you have finished.")}
        first={DESKTOP}
        steps={hold}
        still={2}
      >
        {draw}
      </Film>
    </>
  );
}

const MICROPHONES: Text[] = ["Windows default", "Laptop microphone", "Headset"];
interface MicrophoneScene {
  chosen: Text;
}
const MICROPHONE: Step<MicrophoneScene>[] = [
  { milliseconds: 1600, mouse: { on: '[data-option="Windows default"]' } },
  { milliseconds: 800, mouse: { on: '[data-option="Headset"]' } },
  { milliseconds: 200, isClick: true },
  { milliseconds: 2600, chosen: "Headset" },
];

export function MicrophoneFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Which microphone listens")}
      text={t("Choose the one that you speak into. Windows default follows the settings of Windows.")}
      first={{ chosen: "Windows default" }}
      steps={MICROPHONE}
      still={3}
    >
      {({ chosen }) => (
        <div className="flex h-full flex-col justify-center gap-6 px-14">
          <ul className="rounded-xl bg-surface p-1.5 text-lg shadow-menu">
            {MICROPHONES.map((name) => (
              <li
                key={name}
                data-option={name}
                className={`flex h-11 items-center justify-between rounded-lg px-3 ${
                  name === chosen ? "bg-accent-soft font-medium" : ""
                }`}
              >
                {t(name)}
                {name === chosen && (
                  <svg
                    viewBox="0 0 16 16"
                    className="size-5 fill-none stroke-current stroke-[1.75]"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="m3.5 8.5 3 3 6-7" />
                  </svg>
                )}
              </li>
            ))}
          </ul>
          <Speech isWriting={false} />
        </div>
      )}
    </Film>
  );
}

interface TryScene {
  stage: "idle" | "recording" | "writing" | "done";
}
const BUTTON = { on: '[data-spot="microphone"]' };
const TRY: Step<TryScene>[] = [
  { milliseconds: 1000, mouse: BUTTON },
  { milliseconds: 200, isClick: true },
  { milliseconds: 2300, stage: "recording" },
  { milliseconds: 200, isClick: true },
  { milliseconds: 900, stage: "writing" },
  { milliseconds: 2200, stage: "done" },
];

export function TryFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Test your voice here")}
      text={t("Click, speak, and click again. The text only appears on this page and is not kept.")}
      first={{ stage: "idle" }}
      steps={TRY}
      still={2}
    >
      {({ stage }) => (
        <div className="flex h-full flex-col justify-center px-10">
          <div className="flex h-52 flex-col rounded-xl bg-surface p-5 ring-1 ring-line">
            <div className="flex items-center justify-between text-lg font-medium">
              {t("Try it")}
              <span data-spot="microphone">
                <VoiceButton
                  isRecording={stage === "recording"}
                  isBusy={stage === "writing"}
                  onStart={nothing}
                  onFinish={nothing}
                />
              </span>
            </div>
            <div className="flex flex-1 flex-col justify-center">
              {stage === "done" ? (
                <p className="animate-fade font-khmer text-2xl leading-10 motion-reduce:animate-none">
                  {SPOKEN}
                </p>
              ) : (
                stage !== "idle" && <Speech isWriting={stage === "writing"} />
              )}
            </div>
          </div>
        </div>
      )}
    </Film>
  );
}

interface ModelScene {
  stage: "voice" | "model" | "text";
}
const MODEL: Step<ModelScene>[] = [
  { milliseconds: 2000 },
  { milliseconds: 1500, stage: "model" },
  { milliseconds: 2500, stage: "text" },
];

export function ModelFilm() {
  const { t } = useTexts();
  return (
    <Film
      title={t("Turns your voice into text")}
      text={t("All of it happens on this computer, without the internet. Typing does not need it.")}
      first={{ stage: "voice" }}
      steps={MODEL}
      still={2}
    >
      {({ stage }) => (
        <div className="flex h-full flex-col justify-center px-10">
          <p className="mb-2 text-base text-muted">{t("This computer")}</p>
          <div className="flex h-52 flex-col items-center justify-between rounded-xl bg-surface p-5 ring-1 ring-line">
            <Speech isWriting={stage !== "voice"} />
            <span
              className={`rounded-full px-5 py-1.5 text-lg font-medium transition-colors duration-200 motion-reduce:transition-none ${
                stage === "model" ? "bg-accent text-on-accent" : "bg-accent-soft"
              }`}
            >
              {t("AI model")}
            </span>
            <p
              className={`font-khmer text-2xl leading-10 transition-opacity duration-200 motion-reduce:transition-none ${
                stage === "text" ? "" : "opacity-0"
              }`}
            >
              {SPOKEN}
            </p>
          </div>
        </div>
      )}
    </Film>
  );
}
