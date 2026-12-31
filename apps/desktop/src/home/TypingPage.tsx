import { useTexts } from "../language/LanguageProvider";
import { usePreferences } from "../preferences/usePreferences";
import type { Change } from "../preferences/usePreferences";
import { Choice } from "./Choice";
import { Page } from "./Page";
import { RememberPicks } from "./RememberPicks";
import { SettingRow } from "./SettingRow";
import { ShortcutField } from "./ShortcutField";
import { Switch } from "./Switch";
import { ConvertFilms, ConvertedTextFilms, NumbersFilms, SentenceFilms, TypingFilm } from "./films/TypingFilms";

const NUMBERS = [
  ["latin", "123"],
  ["khmer", "១២៣"],
] as const;

export function TypingPage() {
  const { t, message } = useTexts();
  const { preferences, problem, change } = usePreferences();
  const errorOf = (command: Change) => (problem?.change === command ? problem.message : null);

  return (
    <Page title={t("Typing")}>
      {problem?.change === null && (
        <p role="alert" className="text-danger">
          {message(problem.message)}
        </p>
      )}
      {preferences && (
        <>
          <SettingRow
            id="shortcut"
            title={t("Keyboard shortcut")}
            help={<TypingFilm shortcut={preferences.shortcut} />}
            description={t("Opens the typing box from any app.")}
            error={
              errorOf("set_shortcut") ??
              (preferences.shortcutTaken
                ? t("Another app already uses this shortcut. Choose another one.")
                : null)
            }
          >
            <ShortcutField
              shortcut={preferences.shortcut}
              onChange={(shortcut) => void change("set_shortcut", { shortcut })}
            />
          </SettingRow>
          {preferences.canConvert && (
            <SettingRow
              id="convert-shortcut"
              title={t("Convert selected text")}
              help={
                <ConvertFilms
                  shortcut={preferences.convertShortcut}
                  inBox={preferences.convertInBox}
                />
              }
              description={t("Select what you typed in any app, then press these keys to turn it into Khmer. The icon shakes if it did not work.")}
              error={
                errorOf("set_convert_shortcut") ??
                (preferences.convertShortcutTaken
                  ? t("Another app already uses this shortcut. Choose another one.")
                  : null)
              }
            >
              <ShortcutField
                shortcut={preferences.convertShortcut}
                onChange={(shortcut) => void change("set_convert_shortcut", { shortcut })}
              />
            </SettingRow>
          )}
          {preferences.canConvert && (
            <SettingRow
              id="converted-text"
              title={t("Converted text")}
              help={<ConvertedTextFilms shortcut={preferences.convertShortcut} />}
              description={t("Check it in the typing box before you insert it, or replace the selected text at once.")}
              error={errorOf("set_convert_in_box")}
            >
              <Choice
                id="converted-text"
                options={[
                  ["box", t("Show in box")],
                  ["replace", t("Replace")],
                ]}
                value={preferences.convertInBox ? "box" : "replace"}
                onChange={(place) => void change("set_convert_in_box", { on: place === "box" })}
              />
            </SettingRow>
          )}
          <SettingRow
            id="numbers"
            title={t("Numbers")}
            help={<NumbersFilms />}
            description={t("Which kind comes first. The other one is the next suggestion.")}
            error={errorOf("set_khmer_numbers")}
          >
            <Choice
              id="numbers"
              options={NUMBERS}
              value={preferences.khmerNumbers ? "khmer" : "latin"}
              onChange={(kind) => void change("set_khmer_numbers", { on: kind === "khmer" })}
            />
          </SettingRow>
          <SettingRow
            id="sentence-model"
            title={t("Read the whole sentence")}
            help={<SentenceFilms />}
            description={t("A small AI model on this computer chooses words that fit together. Turn it off if typing feels slow.")}
            error={errorOf("set_sentence_model")}
          >
            <Switch
              id="sentence-model"
              isOn={preferences.sentenceModel}
              onChange={(on) => void change("set_sentence_model", { on })}
            />
          </SettingRow>
          <SettingRow
            id="corrections"
            title={t("Get corrected words")}
            description={t("Once a day, Niyeay downloads words that were corrected for everyone. Nothing you type is sent.")}
            error={errorOf("set_use_corrections")}
          >
            <Switch
              id="corrections"
              isOn={preferences.useCorrections}
              onChange={(on) => void change("set_use_corrections", { on })}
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
