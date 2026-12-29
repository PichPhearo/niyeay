import { useEffect, useState } from "react";
import { useTexts } from "../language/LanguageProvider";
import { VoiceButton } from "../voice/VoiceButton";
import { VoiceWave } from "../voice/VoiceWave";
import { useVoice } from "../voice/useVoice";
import { SettingRow } from "./SettingRow";
import { TryFilm } from "./films/VoiceFilms";

/** Lets the user speak and shows what Niyeay understood. Nothing is kept. */
export function VoiceTest({ hasSounds }: { hasSounds: boolean }) {
  const { t } = useTexts();
  const [text, setText] = useState("");
  const { stage, error, loudness, start, finish, cancel } = useVoice(setText, hasSounds);
  const isRecording = stage === "recording";
  const isWriting = stage === "writing";

  useEffect(() => {
    if (stage !== "starting" && stage !== "recording") {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        cancel();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [stage, cancel]);

  return (
    <div className="border-b border-line">
      {/* The only child, so the line comes after the text and not before it. */}
      <div>
        <SettingRow
          id="voice-test"
          title={t("Try it")}
          help={<TryFilm />}
          description={
            isRecording
              ? t("Listening… Click again to see the text. Esc cancels.")
              : stage === "starting"
                ? t("Wait for the microphone…")
                : isWriting
                  ? t("Writing…")
                  : t("Click the microphone and speak Khmer.")
          }
          error={error}
        >
          <VoiceButton
            isRecording={isRecording}
            isBusy={stage === "starting" || isWriting}
            onStart={() => {
              setText("");
              void start();
            }}
            onFinish={() => void finish()}
          />
        </SettingRow>
      </div>
      {(isRecording || isWriting) && (
        <div className="pb-4">
          <VoiceWave loudness={loudness} isWriting={isWriting} />
        </div>
      )}
      <p role="status" lang="km" className="select-text pb-4 font-khmer text-xl leading-9 empty:hidden">
        {text}
      </p>
    </div>
  );
}
