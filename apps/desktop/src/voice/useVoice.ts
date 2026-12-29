import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { playChime } from "./chime";
import { Loudness } from "./loudness";

/** Must stay below `LONGEST_SECONDS` in `recorder.rs`. */
const LONGEST_SECONDS = 120;
const LEVEL_EVERY_MS = 60;
/** The microphone stays on a little longer, because people let go of the keys
 * while they say the last word. */
const LAST_WORD_MS = 400;

type Stage = "idle" | "starting" | "recording" | "writing";

/** What the talk shortcut asks for. Keep in step with `TalkRequest` in `voice/mod.rs`. */
export type TalkRequest = "toggle" | "start" | "stop";

/**
 * Records speech and turns it into text. The sound never reaches this page.
 * `hasSounds` plays a chime at the start and at the end.
 */
export function useVoice(onText: (text: string) => void, hasSounds: boolean) {
  const [isAvailable, setIsAvailable] = useState(false);
  const [stage, setStage] = useState<Stage>("idle");
  const [error, setError] = useState<string | null>(null);
  const [loudness] = useState(() => new Loudness());
  /** The same as `stage`, but already up to date between two renders. */
  const current = useRef<Stage>("idle");
  /** Counts the starts, because a slow microphone can be started again before it is on. */
  const starts = useRef(0);
  /** The user has finished, but the last word is still recorded. */
  const isEnding = useRef(false);

  const chime = useCallback(
    (kind: "start" | "stop") => {
      if (hasSounds) {
        void playChime(kind);
      }
    },
    [hasSounds],
  );

  const change = useCallback((next: Stage) => {
    current.current = next;
    setStage(next);
  }, []);

  useEffect(() => {
    // A recording from before the page was loaded again has no stop button.
    void invoke("cancel_recording").catch(() => undefined);
    const check = () => invoke<boolean>("has_voice").then(setIsAvailable, () => undefined);
    void check();
    // The user can install and remove voice typing in the main window.
    const stop = listen("voice-changed", check);
    stop.catch(() => undefined);
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  const cancel = useCallback(() => {
    // While the microphone starts, `start` does this once it can.
    if (current.current === "recording") {
      void invoke("cancel_recording").catch(() => undefined);
    }
    if (current.current !== "writing") {
      change("idle");
      setError(null);
    }
  }, [change]);

  // Without the page there is no stop button.
  useEffect(() => cancel, [cancel]);

  const start = useCallback(async () => {
    if (current.current !== "idle") {
      return;
    }
    const thisStart = ++starts.current;
    change("starting");
    setError(null);
    loudness.clear();
    try {
      await invoke("start_recording");
      if (thisStart !== starts.current) {
        return;
      }
      // Cancelled in the meantime. The type checker does not see `cancel`.
      if ((current.current as Stage) === "idle") {
        await invoke("cancel_recording");
      } else {
        change("recording");
        // Not earlier: what the user says before the microphone is on is lost.
        chime("start");
      }
    } catch (reason) {
      if (thisStart === starts.current) {
        setError(String(reason));
        change("idle");
      }
    }
  }, [change, chime, loudness]);

  const finish = useCallback(async () => {
    if (current.current !== "recording" || isEnding.current) {
      return;
    }
    const thisStart = starts.current;
    isEnding.current = true;
    await new Promise((resolve) => setTimeout(resolve, LAST_WORD_MS));
    isEnding.current = false;
    // Cancelled in the meantime, and perhaps started again.
    if ((current.current as Stage) !== "recording" || thisStart !== starts.current) {
      return;
    }
    change("writing");
    chime("stop");
    try {
      const text = await invoke<string>("finish_recording");
      if (text === "") {
        setError("No speech was heard.");
      } else {
        onText(text);
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      change("idle");
    }
  }, [change, chime, onText]);

  const onTalkKey = useCallback(
    (request: TalkRequest) => {
      const isStop =
        request === "stop" || (request === "toggle" && current.current === "recording");
      if (!isStop) {
        void start();
      } else if (current.current === "starting") {
        // The keys were let go before the microphone was on.
        cancel();
        setError("Hold the keys until you have finished speaking.");
      } else {
        void finish();
      }
    },
    [start, finish, cancel],
  );

  useEffect(() => {
    if (stage === "recording") {
      const timer = setTimeout(() => void finish(), LONGEST_SECONDS * 1000);
      return () => clearTimeout(timer);
    }
  }, [stage, finish]);

  useEffect(() => {
    if (stage !== "recording") {
      return;
    }
    let isWaiting = false;
    const timer = setInterval(async () => {
      if (isWaiting) {
        return;
      }
      isWaiting = true;
      try {
        const level = await invoke<number | null>("recording_level");
        if (level !== null) {
          loudness.add(level);
        } else if (current.current === "recording") {
          // Niyeay turned the microphone off, as it does when it is hidden.
          change("idle");
        }
      } catch (reason) {
        if (current.current === "recording") {
          cancel();
          setError(String(reason));
        }
      } finally {
        isWaiting = false;
      }
    }, LEVEL_EVERY_MS);
    return () => clearInterval(timer);
  }, [stage, loudness, change, cancel]);

  return { isAvailable, stage, error, loudness, start, finish, cancel, onTalkKey };
}
