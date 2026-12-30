import type { VoiceSetup } from "../voice/useVoiceSetup";

export type StepName = "language" | "typing" | "permission" | "convert" | "speaking" | "ready";

const STEPS: StepName[] = ["language", "typing", "permission", "convert", "speaking", "ready"];

interface System {
  /** `null` until it is known. */
  voice: VoiceSetup["status"] | null;
  /** The user has to allow Niyeay to insert text. */
  needsPermission: boolean;
  canConvert: boolean;
}

/** The steps of the guide. It only explains what works on this computer. */
export function stepsFor({ voice, needsPermission, canConvert }: System): StepName[] {
  const isLeftOut: Partial<Record<StepName, boolean>> = {
    permission: !needsPermission,
    convert: !canConvert,
    speaking: voice === "notAvailable",
  };
  return STEPS.filter((step) => !isLeftOut[step]);
}
