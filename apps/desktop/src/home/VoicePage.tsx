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

const WAYS_TO_TALK = [
  ["press", "Press to talk"],
  ["hold", "Hold to talk"],
] as const;

export function VoicePage() {
  const { preferences, problem, change } = usePreferences();
  const { setup, error, refresh } = useVoiceSetup();
  const errorOf = (command: Change) => (problem?.change === command ? problem.message : null);
  const loadError = error ?? (problem?.change === null ? problem.message : null);

  return (
    <Page title="Voice">
      {loadError && (
        <p role="alert" className="text-danger">
          {loadError}
        </p>
      )}
      {setup?.status === "notAvailable" && (
        <p className="max-w-prose leading-6">
          Voice typing is not available for this kind of computer yet.
        </p>
      )}
      {setup?.status === "notInstalled" && (
        <VoiceInstall install={setup.install} downloadSize={setup.downloadSize} />
      )}
      {setup?.status === "ready" && preferences && (
        <>
          <SettingRow
            id="microphone"
            title="Microphone"
            description={
              setup.microphones.length === 0
                ? "No microphone was found."
                : preferences.microphone !== null &&
                    setup.microphones.every(({ id }) => id !== preferences.microphone)
                  ? "Your microphone is not connected. Until it is back, Niyeay uses the Windows default."
                  : "Used from the next recording on."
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
            title="Talk shortcut"
            description="Start speaking from any app."
            error={
              errorOf("set_talk_shortcut") ??
              (preferences.talkShortcutTaken
                ? "This shortcut is already in use. Choose another one."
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
            title="How the shortcut works"
            description={
              preferences.holdToTalk
                ? "Hold the keys while you speak. Let go to write."
                : "Press once to speak. Press again to write."
            }
            error={errorOf("set_hold_to_talk")}
          >
            <Choice
              id="way-to-talk"
              options={WAYS_TO_TALK}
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
        <div className="mt-6 flex max-w-prose flex-col gap-2 text-[13px] leading-5 text-muted">
          <p>
            Voice typing works on your computer. Your recordings are never saved or sent. Its memory
            is free again after five minutes without use.
          </p>
          <p>The voice model is Krama Khmer ASR v3 by Nukthean, Apache 2.0.</p>
        </div>
      )}
    </Page>
  );
}
