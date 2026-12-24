import { usePreferences } from "../preferences/usePreferences";
import type { Change, Theme } from "../preferences/usePreferences";
import { playChime } from "../voice/chime";
import { Choice } from "./Choice";
import { ConvertDemo } from "./ConvertDemo";
import { Help } from "./Help";
import { Page } from "./Page";
import { RememberPicks } from "./RememberPicks";
import { SettingRow } from "./SettingRow";
import { ShortcutField } from "./ShortcutField";
import { Switch } from "./Switch";

const THEMES: [Theme, string][] = [
  ["system", "System"],
  ["light", "Light"],
  ["dark", "Dark"],
];

const NUMBERS = [
  ["latin", "123"],
  ["khmer", "១២៣"],
] as const;

const CONVERTED_TEXT = [
  ["box", "Show in box"],
  ["replace", "Replace"],
] as const;

export function GeneralPage() {
  const { preferences, problem, change } = usePreferences();
  const errorOf = (command: Change) => (problem?.change === command ? problem.message : null);

  return (
    <Page title="General">
      {problem?.change === null && (
        <p role="alert" className="text-danger">
          {problem.message}
        </p>
      )}
      {preferences && (
        <>
          <SettingRow
            id="startup"
            title="Start with Windows"
            description={
              preferences.canStartWithWindows
                ? "Niyeay is ready as soon as you sign in."
                : "Only works in an installed copy of Niyeay, not in a development build."
            }
            error={errorOf("set_start_with_windows")}
          >
            <Switch
              id="startup"
              isOn={preferences.startsWithWindows}
              disabled={!preferences.canStartWithWindows}
              onChange={(on) => void change("set_start_with_windows", { on })}
            />
          </SettingRow>
          <SettingRow
            id="theme"
            title="Theme"
            description="System follows the colours of Windows."
            error={errorOf("set_theme")}
          >
            <Choice
              id="theme"
              options={THEMES}
              value={preferences.theme}
              onChange={(theme) => void change("set_theme", { theme })}
            />
          </SettingRow>
          <SettingRow
            id="sounds"
            title="Sound effects"
            description="Short sounds when voice typing starts and stops."
            error={errorOf("set_sounds")}
          >
            <Switch
              id="sounds"
              isOn={preferences.sounds}
              onChange={async (on) => {
                if ((await change("set_sounds", { on })) && on) {
                  void playChime("start");
                }
              }}
            />
          </SettingRow>
          <SettingRow
            id="shortcut"
            title="Keyboard shortcut"
            description="Opens the typing box from any app."
            error={
              errorOf("set_shortcut") ??
              (preferences.shortcutTaken
                ? "Another app already uses this shortcut. Choose another one."
                : null)
            }
          >
            <ShortcutField
              shortcut={preferences.shortcut}
              onChange={(shortcut) => void change("set_shortcut", { shortcut })}
            />
          </SettingRow>
          <SettingRow
            id="convert-shortcut"
            title="Convert selected text"
            description="Select what you typed in any app, then press these keys to turn it into Khmer. The icon shakes if it did not work."
            error={
              errorOf("set_convert_shortcut") ??
              (preferences.convertShortcutTaken
                ? "Another app already uses this shortcut. Choose another one."
                : null)
            }
          >
            <ShortcutField
              shortcut={preferences.convertShortcut}
              onChange={(shortcut) => void change("set_convert_shortcut", { shortcut })}
            />
          </SettingRow>
          <SettingRow
            id="converted-text"
            title="Converted text"
            help={
              <Help label="How the two options work">
                <ConvertDemo shortcut={preferences.convertShortcut} />
              </Help>
            }
            description="Check it in the typing box before you insert it, or replace the selected text at once."
            error={errorOf("set_convert_in_box")}
          >
            <Choice
              id="converted-text"
              options={CONVERTED_TEXT}
              value={preferences.convertInBox ? "box" : "replace"}
              onChange={(place) => void change("set_convert_in_box", { on: place === "box" })}
            />
          </SettingRow>
          <SettingRow
            id="numbers"
            title="Numbers"
            description="Which kind comes first. The other one is the next suggestion."
            error={errorOf("set_khmer_numbers")}
          >
            <Choice
              id="numbers"
              options={NUMBERS}
              value={preferences.khmerNumbers ? "khmer" : "latin"}
              onChange={(kind) => void change("set_khmer_numbers", { on: kind === "khmer" })}
            />
          </SettingRow>
          <RememberPicks
            isOn={preferences.rememberPicks}
            error={errorOf("set_remember_picks")}
            onChange={(on) => void change("set_remember_picks", { on })}
          />
        </>
      )}
    </Page>
  );
}
