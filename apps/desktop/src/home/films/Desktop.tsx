import { Fragment, useEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import { useTexts } from "../../language/LanguageProvider";
import type { Text } from "../../language/texts";
import { keyNames } from "../../system";
import { SuggestionPanel } from "../../typing/SuggestionPanel";
import type { Suggestion } from "../../typing/engine";
import { VoiceButton } from "../../voice/VoiceButton";
import { VoiceWave } from "../../voice/VoiceWave";
import { Loudness } from "../../voice/loudness";
import { BoxHeader } from "../../window/BoxHeader";
import { InsertButton } from "../../window/InsertButton";
import { NiyeaySymbol } from "../../window/NiyeaySymbol";

const nothing = () => undefined;

/** The typing box. */
export interface BoxScene {
  /** Each word is a place for the mouse: `[data-word="1"]`. */
  words: string[];
  /** The word that the text cursor is behind. Otherwise the last one. */
  caretAfter?: number;
  suggestions?: Suggestion[];
  selected?: number;
  /** The speech is being recorded or turned into text. `held` while the keys are down. */
  voice?: "listening" | "held" | "writing";
}

/** A screen with a chat, the floating icon and the typing box. */
export interface DesktopScene {
  /** The text in the chat, or `null` when there is no chat. */
  chat: string | null;
  isSelected: boolean;
  /** Keys in the picture, like `Ctrl+Alt+K`. */
  keys: string | null;
  areKeysDown: boolean;
  icon: "none" | "still" | "jumps" | "shakes";
  box: BoxScene | null;
  /** What else happens, for example a sound. */
  note: Text | null;
  /** The choice in the settings, and the one that is on. */
  choice: { options: Text[]; chosen: Text } | null;
  /** Colours of Niyeay. `null` for the ones that it has now. */
  theme: "light" | "dark" | null;
}

export const DESKTOP: DesktopScene = {
  chat: "",
  isSelected: false,
  keys: null,
  areKeysDown: false,
  icon: "still",
  box: null,
  note: null,
  choice: null,
  theme: null,
};

const ICON_MOTIONS: Record<DesktopScene["icon"], string> = {
  none: "scale-50 opacity-0",
  still: "",
  jumps: "animate-delivered",
  shakes: "animate-refused",
};

export function Desktop({ scene }: { scene: DesktopScene }) {
  const { chat, isSelected, keys, areKeysDown, icon, box, note, choice, theme } = scene;
  const { t } = useTexts();
  return (
    <>
      {chat !== null && (
        <Chat>
          <span data-spot="chat" className="relative inline-block min-h-8">
            <span
              // Follows the mouse exactly, because both move in the same way.
              className={`absolute inset-0 origin-left bg-accent-soft ease-film ${
                isSelected
                  ? "transition-transform duration-600 motion-reduce:transition-none"
                  : "scale-x-0"
              }`}
            />
            <span className="relative">{chat}</span>
          </span>
          {box === null && !isSelected && <Caret />}
        </Chat>
      )}
      <div data-theme={theme ?? undefined} className="text-ink">
        <Box box={box} />
        <span
          className={`absolute bottom-2.5 right-2.5 grid size-10 place-items-center rounded-[14px] bg-accent text-on-accent shadow-floating transition-[scale,opacity] duration-300 ease-grow ${ICON_MOTIONS[icon]}`}
        >
          <NiyeaySymbol className="size-6.5" />
        </span>
      </div>
      {keys && <Keys keys={keys} areDown={areKeysDown} />}
      {choice && <Choices {...choice} />}
      {note && (
        <p className="absolute bottom-4 left-4 animate-fade rounded-full bg-surface px-4 py-1.5 text-base ring-1 ring-line motion-reduce:animate-none">
          {t(note)}
        </p>
      )}
    </>
  );
}

/** Another program. */
function Chat({ children }: { children: ReactNode }) {
  const { t } = useTexts();
  return (
    <div className="absolute inset-x-2.5 top-2.5 h-20 rounded-lg bg-surface ring-1 ring-line">
      <div className="flex h-7 items-center gap-1.5 border-b border-line px-2.5">
        <i className="size-2 rounded-full bg-scroll" />
        <i className="size-2 rounded-full bg-scroll" />
        <i className="size-2 rounded-full bg-scroll" />
        <span className="ml-1 text-[13px] text-muted">{t("Chat")}</span>
      </div>
      <div className="flex items-center px-4 py-2.5 font-khmer text-xl leading-8">{children}</div>
    </div>
  );
}

function Caret() {
  // It must not push the letters apart.
  return <span className="-mx-px h-6 w-0.5 shrink-0 bg-accent" />;
}

/** Looks like the typing box in `App.tsx`, and opens and closes in the same way. */
function Box({ box }: { box: BoxScene | null }) {
  const { t } = useTexts();
  // It still shows its text while it closes.
  const last = useRef<BoxScene>({ words: [] });
  if (box) {
    last.current = box;
  }
  const { words, suggestions, voice } = last.current;
  const { caretAfter = words.length - 1, selected = 0 } = last.current;
  const isRecording = voice === "listening" || voice === "held";
  const title =
    voice === "held"
      ? t("Listening… Let go to write")
      : voice === "listening"
        ? t("Listening… Esc cancels")
        : voice === "writing"
          ? t("Writing…")
          : t("To: {app}", { app: t("Chat") });

  return (
    <div
      className={`absolute bottom-[60px] right-2.5 flex h-45 w-85 origin-[calc(100%-20px)_calc(100%+30px)] flex-col overflow-hidden rounded-2xl bg-surface shadow-floating motion-reduce:transition-none ${
        box
          ? "transition-[scale,opacity] duration-220 ease-grow"
          : "scale-[0.2] opacity-0 transition-[scale,opacity] duration-180 ease-shrink"
      }`}
    >
      <BoxHeader title={title} onDrag={nothing} onClose={nothing} />
      <div className="flex min-h-0 flex-1 items-start">
        <p className="flex min-h-9 min-w-0 flex-1 items-center px-3 py-0.5 font-khmer text-xl leading-8">
          {words.map((word, index) => (
            <Fragment key={index}>
              <span data-word={index}>{word}</span>
              {index === caretAfter && <Caret />}
            </Fragment>
          ))}
          {words.length === 0 && (
            <>
              <Caret />
              <span className="text-muted">{t("Type here, like knhom")}</span>
            </>
          )}
        </p>
        <div className="flex shrink-0 gap-1 py-0.5 pr-2">
          <span data-spot="microphone">
            <VoiceButton
              isRecording={isRecording}
              isBusy={voice === "writing"}
              onStart={nothing}
              onFinish={nothing}
            />
          </span>
          <span data-spot="insert">
            <InsertButton target={t("Chat")} disabled={words.length === 0} onClick={nothing} />
          </span>
        </div>
      </div>
      {suggestions ? (
        <section className="h-28 shrink-0 border-t border-line p-1.5">
          <SuggestionPanel suggestions={suggestions} selected={selected} onChoose={nothing} />
        </section>
      ) : (
        voice && (
          <section className="shrink-0 border-t border-line p-1.5">
            <Speech isWriting={!isRecording} />
          </section>
        )
      )}
    </div>
  );
}

/** The wave of somebody who speaks. No microphone is used. */
export function Speech({ isWriting }: { isWriting: boolean }) {
  const [loudness] = useState(() => new Loudness());
  useEffect(() => {
    let time = 0;
    const speak = () => {
      time += 1;
      // Words of different length and loudness, with short breaks.
      const word = Math.max(0, Math.sin(time / 2.3) + 0.5 * Math.sin(time / 0.9));
      loudness.add(0.09 * word * word);
    };
    // So that a still picture has a wave too.
    for (let count = 0; count < 20; count += 1) {
      speak();
    }
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    const timer = setInterval(speak, 60);
    return () => clearInterval(timer);
  }, [loudness]);
  return <VoiceWave loudness={loudness} isWriting={isWriting} />;
}

function Keys({ keys, areDown }: { keys: string; areDown: boolean }) {
  return (
    <div className="absolute bottom-3.5 left-4 flex animate-fade gap-1.5 motion-reduce:animate-none">
      {keyNames(keys).map((key) => (
        <kbd
          key={key}
          className={`rounded-lg px-3 py-1 font-sans text-base font-medium transition duration-100 ease-out motion-reduce:transition-none ${
            areDown
              ? "translate-y-0.5 bg-accent text-on-accent ring-1 ring-accent"
              : "bg-surface shadow-[0_2px_0_var(--line)] ring-1 ring-line"
          }`}
        >
          {key}
        </kbd>
      ))}
    </div>
  );
}

/** Looks like `Choice`, without fields that would belong to the real one. */
function Choices({ options, chosen }: { options: Text[]; chosen: Text }) {
  const { t } = useTexts();
  return (
    <div className="absolute bottom-3.5 left-4 flex rounded-lg bg-surface p-0.5 ring-1 ring-line">
      {options.map((option) => (
        <span
          key={option}
          data-option={option}
          className={`flex h-8 items-center rounded-md px-3.5 text-base ${
            option === chosen ? "bg-accent-soft font-medium" : "text-muted"
          }`}
        >
          {t(option)}
        </span>
      ))}
    </div>
  );
}
