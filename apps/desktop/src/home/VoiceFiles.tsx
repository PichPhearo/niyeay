import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "../Button";
import { Phrase, useTexts } from "../language/LanguageProvider";
import { ExternalLink } from "./ExternalLink";
import { SettingRow } from "./SettingRow";
import { megabytes } from "./bytes";
import { ModelFilm } from "./films/VoiceFilms";
import { VOICE_MODEL } from "./voiceModel";

interface Props {
  size: number;
  canRemove: boolean;
}

/** Shows which AI model writes the speech, and removes it after asking once more. */
export function VoiceFiles({ size, canRemove }: Props) {
  const { t } = useTexts();
  const [isAsking, setIsAsking] = useState(false);
  const [isRemoving, setIsRemoving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const remove = async () => {
    setIsRemoving(true);
    try {
      // The page hears about it and shows the download again.
      await invoke("remove_voice");
    } catch (reason) {
      setError(String(reason));
      setIsAsking(false);
    }
    setIsRemoving(false);
  };

  return (
    <SettingRow
      id="voice-files"
      title={t("AI model")}
      help={<ModelFilm />}
      description={
        <>
          <span className="block text-ink">
            <Phrase
              text="{model} by {author}"
              parts={{
                model: <ExternalLink to="voiceModel">{VOICE_MODEL.name}</ExternalLink>,
                author: VOICE_MODEL.author,
              }}
            />
          </span>
          {t(
            canRemove
              ? "{size}, {license} license. Typing works without it."
              : "{size}, {license} license. Chosen with NIYEAY_VOICE_MODEL.",
            { size: megabytes(size), license: VOICE_MODEL.license },
          )}
        </>
      }
      error={error}
    >
      {!canRemove ? null : isAsking ? (
        <div className="flex gap-2">
          <Button autoFocus disabled={isRemoving} onClick={() => setIsAsking(false)}>
            {t("Keep")}
          </Button>
          <Button isMain disabled={isRemoving} onClick={() => void remove()}>
            {t("Remove")}
          </Button>
        </div>
      ) : (
        <Button onClick={() => setIsAsking(true)}>{t("Remove…")}</Button>
      )}
    </SettingRow>
  );
}
