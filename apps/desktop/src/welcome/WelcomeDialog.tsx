import { useEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import { Button } from "../Button";
import { WindowBar } from "../home/WindowBar";
import { useTexts } from "../language/LanguageProvider";
import type { Language } from "../language/texts";
import type { Preferences } from "../preferences/usePreferences";
import { IS_MAC } from "../system";
import { useVoiceSetup } from "../voice/useVoiceSetup";
import { Keys } from "./Keys";
import { LanguageStep } from "./LanguageStep";
import { PermissionStep } from "./PermissionStep";
import { VoiceDownload } from "./VoiceDownload";
import {
  ConvertScene,
  LanguageScene,
  PermissionScene,
  ReadyScene,
  SpeakingScene,
  TypingScene,
} from "./drawings/scenes";
import { stepsFor } from "./steps";
import type { StepName } from "./steps";

const SCENES = {
  language: LanguageScene,
  typing: TypingScene,
  permission: PermissionScene,
  convert: ConvertScene,
  speaking: SpeakingScene,
  ready: ReadyScene,
} satisfies Record<StepName, () => ReactNode>;

interface Props {
  preferences: Preferences;
  onLanguage: (language: Language) => void;
  /** The user finished the guide or does not want it. */
  onClose: () => void;
}

/** The guide that new users see once. The page "About" shows it again. */
export function WelcomeDialog({ preferences, onLanguage, onClose }: Props) {
  const { t } = useTexts();
  const { setup } = useVoiceSetup();
  const dialog = useRef<HTMLDialogElement>(null);
  const [position, setPosition] = useState(0);
  const steps = stepsFor({
    voice: setup?.status ?? null,
    needsPermission: IS_MAC,
    canConvert: preferences.canConvert,
  });
  const step = steps[position] ?? "ready";
  const isLast = step === "ready";
  const Picture = SCENES[step];

  useEffect(() => {
    dialog.current?.showModal();
    // Otherwise a button of the window bar would have the focus.
    dialog.current?.focus();
  }, []);

  // Without its download, voice typing does not work yet.
  const missingVoice = setup?.status === "notInstalled" ? setup : null;

  const shortcut = (
    keys: string,
    isTaken: boolean,
    page: "Typing" | "Voice",
    isLarge = true,
  ) => (
    <div className="flex flex-col items-center gap-2">
      <Keys shortcut={keys} isLarge={isLarge} />
      {isTaken && (
        <p className="text-[13px] text-danger">
          {t("Another app already uses these keys. Choose others on the page “{page}”.", {
            page: t(page),
          })}
        </p>
      )}
    </div>
  );

  const contents: Record<StepName, { title: string; text: ReactNode; more: ReactNode }> = {
    language: {
      title: t("Welcome to Niyeay"),
      // In both languages, because nobody has chosen yet.
      text: (
        <>
          <span lang="en">Choose your language</span> · <span lang="km">ជ្រើសរើសភាសារបស់អ្នក</span>
        </>
      ),
      more: <LanguageStep value={preferences.language} onChange={onLanguage} />,
    },
    typing: {
      title: t("Type with Latin letters"),
      text: t(
        "Press these keys in any app and type the way you chat. Then press Ctrl+Enter to put the Khmer text into the app.",
      ),
      more: shortcut(preferences.shortcut, preferences.shortcutTaken, "Typing"),
    },
    permission: {
      title: t("Let Niyeay insert text"),
      text: t(
        "macOS needs your permission for this. Open the system settings and turn on Niyeay under “Accessibility”.",
      ),
      more: <PermissionStep />,
    },
    convert: {
      title: t("Convert what you already typed"),
      text: t("Select the text in any app and press these keys. It turns into Khmer."),
      more: shortcut(preferences.convertShortcut, preferences.convertShortcutTaken, "Typing"),
    },
    speaking: {
      title: t("Speak instead of typing"),
      text: t(
        preferences.holdToTalk
          ? "Hold these keys and speak Khmer. Let go, and Niyeay writes what you said."
          : "Press these keys and speak Khmer. Press them again, and Niyeay writes what you said.",
      ),
      more: (
        <div className="flex w-full flex-col items-center gap-2">
          {shortcut(
            preferences.talkShortcut,
            preferences.talkShortcutTaken,
            "Voice",
            !missingVoice,
          )}
          {missingVoice && (
            <VoiceDownload
              install={missingVoice.install}
              downloadSize={missingVoice.downloadSize}
            />
          )}
          {setup?.status === "ready" && (
            <p role="status" className="font-medium">
              ✓ {t("Voice typing is ready.")}
            </p>
          )}
        </div>
      ),
    },
    ready: {
      title: t("You are ready"),
      text: t(
        "Click the Niyeay icon on your screen at any time, or use these keys. If you close this window, Niyeay stays near the clock.",
      ),
      more: (
        <dl className="flex w-full max-w-sm flex-col gap-1.5">
          {(
            [
              ["typing", "Open the typing box", preferences.shortcut],
              ["convert", "Convert selected text", preferences.convertShortcut],
              ["speaking", "Start speaking", preferences.talkShortcut],
            ] as const
          )
            .filter(([name]) => steps.includes(name))
            .map(([name, label, keys]) => (
              <div key={name} className="flex min-h-7 items-center justify-between gap-4">
                <dt>{t(label)}</dt>
                <dd>
                  {name === "speaking" && missingVoice ? (
                    // The keys do nothing yet.
                    <span className="text-muted">
                      {missingVoice.install.stage === "idle"
                        ? t("Download it on the page “Voice”")
                        : t("Downloading…")}
                    </span>
                  ) : (
                    <Keys shortcut={keys} />
                  )}
                </dd>
              </div>
            ))}
        </dl>
      ),
    },
  };
  const { title, text, more } = contents[step];

  return (
    <dialog
      ref={dialog}
      tabIndex={-1}
      aria-labelledby="welcome-title"
      onClose={onClose}
      className="m-auto max-h-[calc(100vh-5.5rem)] w-[min(35rem,calc(100vw-2rem))] animate-fade overflow-hidden rounded-2xl outline-none bg-surface text-sm text-ink shadow-dialog backdrop:animate-fade backdrop:bg-black/40 open:flex open:flex-col motion-reduce:animate-none motion-reduce:backdrop:animate-none"
    >
      {/* An open dialog blocks the rest of the page, but not the window itself. */}
      <div className="fixed inset-x-0 top-0">
        <WindowBar />
      </div>
      {/* The drawings are black ink on paper, also in the dark theme. */}
      <div data-theme="light" className="h-56 shrink-0 bg-page [@media(max-height:612px)]:h-24">
        <div key={step} className="h-full animate-fade motion-reduce:animate-none">
          <Picture />
        </div>
      </div>
      <div
        aria-live="polite"
        // In a low window, the text scrolls and the buttons stay.
        className="flex min-h-57 flex-col items-center gap-2 overflow-y-auto px-8 pt-6 text-center [@media(max-height:612px)]:min-h-0 [@media(max-height:612px)]:pt-3"
      >
        <h2 id="welcome-title" className="text-xl font-semibold leading-8">
          {title}
        </h2>
        <p className="max-w-md leading-6 text-muted">{text}</p>
        <div className="mt-3 flex w-full justify-center">{more}</div>
      </div>
      <div className="grid shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-4 p-5">
        <div>
          {position === 0 ? (
            <Button onClick={onClose}>{t("Skip")}</Button>
          ) : (
            <Button onClick={() => setPosition(position - 1)}>{t("Back")}</Button>
          )}
        </div>
        <div
          role="img"
          aria-label={t("Step {number} of {count}", { number: position + 1, count: steps.length })}
          className="flex gap-1.5"
        >
          {steps.map((name, index) => (
            <span
              key={name}
              className={`size-2 rounded-full transition-colors motion-reduce:transition-none ${
                index === position ? "bg-accent" : "bg-scroll"
              }`}
            />
          ))}
        </div>
        <div className="text-right">
          <Button
            isMain
            onClick={() => (isLast ? onClose() : setPosition(position + 1))}
          >
            {t(isLast ? "Start using Niyeay" : "Next")}
          </Button>
        </div>
      </div>
    </dialog>
  );
}
