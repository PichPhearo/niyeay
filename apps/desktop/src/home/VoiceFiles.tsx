import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "../Button";
import { SettingRow } from "./SettingRow";
import { megabytes } from "./bytes";

interface Props {
  size: number;
  canRemove: boolean;
}

/** Shows how much space the voice model needs, and removes it after asking once more. */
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
      title="Voice model"
      description={
        canRemove
          ? `Installed, ${megabytes(size)}. Typing works without it.`
          : `Installed, ${megabytes(size)}. This development copy uses the one in the source code folder.`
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
