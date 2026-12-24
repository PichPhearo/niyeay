import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "../Button";
import { SettingRow } from "./SettingRow";
import { Switch } from "./Switch";

interface Props {
  isOn: boolean;
  error: string | null;
  onChange: (isOn: boolean) => void;
}

/** Turns remembering on or off, and forgets everything after asking once more. */
export function RememberPicks({ isOn, error, onChange }: Props) {
  const [stage, setStage] = useState<"idle" | "asking" | "done">("idle");
  const [problem, setProblem] = useState<string | null>(null);

  const forget = async () => {
    try {
      await invoke("forget_picks");
      setProblem(null);
      setStage("done");
    } catch (reason) {
      setProblem(String(reason));
      setStage("idle");
    }
  };

  return (
    <SettingRow
      id="remember-picks"
      title="Remember my choices"
      description="A word you pick from the suggestions comes first next time. Only saved on this computer."
      error={error ?? problem}
    >
      <div className="flex shrink-0 items-center gap-3">
        <span role="status" className="text-[13px] text-muted empty:hidden">
          {stage === "done" ? "Forgotten" : ""}
        </span>
        {stage === "asking" ? (
          <div className="flex gap-2">
            <Button autoFocus onClick={() => setStage("idle")}>
              Keep
            </Button>
            <Button isMain onClick={() => void forget()}>
              Forget all
            </Button>
          </div>
        ) : (
          <Button autoFocus={stage === "done"} onClick={() => setStage("asking")}>
            Forget…
          </Button>
        )}
        <Switch id="remember-picks" isOn={isOn} onChange={onChange} />
      </div>
    </SettingRow>
  );
}
