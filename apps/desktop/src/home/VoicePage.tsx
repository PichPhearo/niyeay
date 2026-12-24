import { useTexts } from "../language/LanguageProvider";
import { usePreferences } from "../preferences/usePreferences";
import type { Change } from "../preferences/usePreferences";
import { useVoiceSetup } from "../voice/useVoiceSetup";
import { Choice } from "./Choice";
import { MicrophoneChoice } from "./MicrophoneChoice";
import { Page } from "./Page";
import { SettingRow } from "./SettingRow";
import { ShortcutField } from "./ShortcutField";
import { VoiceFiles } from "./VoiceFiles";
import { VoiceInstall } from "./VoiceInstall";
import { VoiceTest } from "./VoiceTest";
import { MicrophoneFilm, TalkFilm, WaysToTalkFilms } from "./films/VoiceFilms";

export function VoicePage() {
  const { t, message } = useTexts();
  const { preferences, problem, change } = usePreferences();
  const { setup, error, refresh } = useVoiceSetup();
  const errorOf = (command: Change) => (problem?.change === command ? problem.message : null);
  const loadError = error ?? (problem?.change === null ? problem.message : null);

  return (
    <Page title={t("Voice")}>
      {loadError && (
        <p role="alert" className="text-danger">
          {message(loadError)}
        </p>
      )}
      {setup?.status === "notAvailable" && (
        <p className="max-w-prose leading-6">
          {t("Voice typing is not available for this kind of computer yet.")}
        </p>
      )}
      {setup?.status === "notInstalled" && (
        <VoiceInstall install={setup.install} downloadSize={setup.downloadSize} />
      )}
      {setup?.status === "ready" && preferences && (
        <>
          <SettingRow
            id="microphone"
            title={t("Microphone")}
            help={<MicrophoneFilm />}
            description={
              setup.microphones.length === 0
                ? t("No microphone was found.")
                : preferences.microphone !== null &&
                    setup.microphones.every(({ id }) => id !== preferences.microphone)
                  ? t("Your microphone is not connected. Until it is back, Niyeay uses the Windows default.")
                  : t("Used from the next recording on.")
            }
            error={errorOf("set_microphone")}
          >
            <MicrophoneChoice
              id="microphone"
              microphones={setup.microphones}
              chosen={preferences.microphone}
              onChange={(id) => void change("set_microphone", { id })}
              onOpen={refresh}
            />
          </SettingRow>
          <SettingRow
            id="talk-shortcut"
            title={t("Talk shortcut")}
            help={
              <TalkFilm shortcut={preferences.talkShortcut} isHeld={preferences.holdToTalk} />
            }
            description={t("Start speaking from any app.")}
            error={
              errorOf("set_talk_shortcut") ??
              (preferences.talkShortcutTaken
                ? t("This shortcut is already in use. Choose another one.")
                : null)
            }
          >
            <ShortcutField
              shortcut={preferences.talkShortcut}
              onChange={(shortcut) => void change("set_talk_shortcut", { shortcut })}
            />
          </SettingRow>
          <SettingRow
            id="way-to-talk"
            title={t("How the shortcut works")}
            help={<WaysToTalkFilms shortcut={preferences.talkShortcut} />}
            description={
              preferences.holdToTalk
                ? t("Hold the keys while you speak. Let go to write.")
                : t("Press once to speak. Press again to write.")
            }
            error={errorOf("set_hold_to_talk")}
          >
            <Choice
              id="way-to-talk"
              options={[
                ["press", t("Press to talk")],
                ["hold", t("Hold to talk")],
              ]}
              value={preferences.holdToTalk ? "hold" : "press"}
              onChange={(way) => void change("set_hold_to_talk", { on: way === "hold" })}
            />
          </SettingRow>
          <VoiceTest hasSounds={preferences.sounds} />
          {setup.installedSize !== null && (
            <VoiceFiles size={setup.installedSize} canRemove={!setup.isDevelopment} />
          )}
        </>
      )}
      {setup?.status === "ready" && (
        <p className="mt-6 max-w-prose text-[13px] leading-5 text-muted">
          {t(
            "Voice typing works on your computer. Your recordings are never saved or sent. Its memory is free again after five minutes without use.",
          )}
        </p>
      )}
    </Page>
  );
}
