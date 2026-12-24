import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "../Button";
import { ExternalLink } from "./ExternalLink";
import { SettingRow } from "./SettingRow";
import { megabytes } from "./bytes";
import { VOICE_MODEL } from "./voiceModel";

interface Props {
  size: number;
  canRemove: boolean;
}

/** Shows which AI model writes the speech, and removes it after asking once more. */
export function VoiceFiles({ size, canRemove }: Props) {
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
      title="AI model"
      description={
        <>
          <span className="block text-ink">
            <ExternalLink to="voiceModel">{VOICE_MODEL.name}</ExternalLink> by {VOICE_MODEL.author}
          </span>
          {megabytes(size)}, {VOICE_MODEL.license} license.{" "}
          {canRemove ? "Typing works without it." : "Chosen with NIYEAY_VOICE_MODEL."}
        </>
      }
      error={error}
    >
      {!canRemove ? null : isAsking ? (
        <div className="flex gap-2">
          <Button autoFocus disabled={isRemoving} onClick={() => setIsAsking(false)}>
            Keep
          </Button>
          <Button isMain disabled={isRemoving} onClick={() => void remove()}>
            Remove
          </Button>
        </div>
      ) : (
        <Button onClick={() => setIsAsking(true)}>Remove…</Button>
      )}
    </SettingRow>
  );
}
