/** Two short notes each, in hertz: up when Niyeay listens, down when it stops. */
const NOTES = {
  start: [660, 880],
  stop: [880, 660],
} as const;

const NOTE_SECONDS = 0.075;
/** How long a note takes to fade away. */
const FADE_SECONDS = 0.12;
const VOLUME = 0.08;

let context: AudioContext | null = null;
let sleep: ReturnType<typeof setTimeout> | undefined;

/** Plays a soft sound. Without speakers nothing happens. */
export async function playChime(kind: keyof typeof NOTES): Promise<void> {
  try {
    context ??= new AudioContext();
    clearTimeout(sleep);
    await context.resume();
    const output = context;
    NOTES[kind].forEach((frequency, index) => {
      const start = output.currentTime + 0.01 + index * NOTE_SECONDS;
      const end = start + FADE_SECONDS;
      const tone = new OscillatorNode(output, { frequency });
      const volume = new GainNode(output, { gain: 0 });
      // A sudden start or end would click.
      volume.gain.setValueAtTime(0, start);
      volume.gain.linearRampToValueAtTime(VOLUME, start + 0.01);
      volume.gain.exponentialRampToValueAtTime(0.0001, end);
      tone.connect(volume).connect(output.destination);
      tone.start(start);
      tone.stop(end);
    });
    // An open sound output keeps the computer from saving power.
    sleep = setTimeout(() => void output.suspend(), 1000);
  } catch {
    // The sound is only a help. The button and the wave show the same.
  }
}
