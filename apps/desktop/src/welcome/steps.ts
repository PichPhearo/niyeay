import type { VoiceSetup } from "../voice/useVoiceSetup";

export type StepName = "language" | "typing" | "convert" | "speaking" | "ready";

const STEPS: StepName[] = ["language", "typing", "convert", "speaking", "ready"];

/** The steps of the guide. `voice` is `null` until it is known. */
export function stepsFor(voice: VoiceSetup["status"] | null): StepName[] {
  return voice === "notAvailable" ? STEPS.filter((step) => step !== "speaking") : STEPS;
}
