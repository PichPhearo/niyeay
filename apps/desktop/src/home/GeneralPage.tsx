import { useTexts } from "../language/LanguageProvider";
import { LANGUAGES } from "../language/languages";
import { usePreferences } from "../preferences/usePreferences";
import type { Change } from "../preferences/usePreferences";
import { playChime } from "../voice/chime";
import { IS_MAC } from "../system";
import { Choice } from "./Choice";
import { InsertPermission } from "./InsertPermission";
import { Page } from "./Page";
import { SettingRow } from "./SettingRow";
import { Switch } from "./Switch";
import { SoundsFilm, StartupFilm, ThemeFilm } from "./films/GeneralFilms";

export function GeneralPage() {
  const { t, message } = useTexts();
  const { preferences, problem, change } = usePreferences();
  const errorOf = (command: Change) => (problem?.change === command ? problem.message : null);

  return (
    <Page title={t("General")}>
      {problem?.change === null && (
        <p role="alert" className="text-danger">
          {message(problem.message)}
        </p>
      )}
      {preferences && (
        <>
          {IS_MAC && <InsertPermission />}
          <SettingRow
            id="startup"
            title={t("Start with Windows")}
            help={<StartupFilm />}
            description={t(
              preferences.canStartWithWindows
                ? "Niyeay is ready as soon as you sign in."
                : IS_MAC
                  ? "Only works after you move Niyeay into the “Applications” folder."
                  : "Only works in an installed copy of Niyeay, not in a development build.",
            )}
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
            id="language"
            title={t("Language (ភាសា)")}
            description={t("For the menus and pages of Niyeay. Typing stays the same.")}
            error={errorOf("set_language")}
          >
            <Choice
              id="language"
              options={LANGUAGES}
              value={preferences.language}
              onChange={(language) => void change("set_language", { language })}
            />
          </SettingRow>
          <SettingRow
            id="theme"
            title={t("Theme")}
            help={<ThemeFilm />}
            description={t("System follows the colours of Windows.")}
            error={errorOf("set_theme")}
          >
            <Choice
              id="theme"
              options={[
                ["system", t("System")],
                ["light", t("Light")],
                ["dark", t("Dark")],
              ]}
              value={preferences.theme}
              onChange={(theme) => void change("set_theme", { theme })}
            />
          </SettingRow>
          <SettingRow
            id="sounds"
            title={t("Sound effects")}
            help={<SoundsFilm />}
            description={t("Short sounds when voice typing starts and stops.")}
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
          {!IS_MAC && (
            <SettingRow
              id="updates"
              title={t("Look for updates")}
              description={
                preferences.canUpdate
                  ? t("Once a day, Niyeay asks GitHub for the newest version number. Nothing you type is sent, and nothing is installed without your click.")
                  : t("Only works in an installed copy of Niyeay, not in a development build.")
              }
              error={errorOf("set_check_updates")}
            >
              <Switch
                id="updates"
                isOn={preferences.canUpdate && preferences.checkUpdates}
                disabled={!preferences.canUpdate}
                onChange={(on) => void change("set_check_updates", { on })}
              />
            </SettingRow>
          )}
        </>
      )}
    </Page>
  );
}
