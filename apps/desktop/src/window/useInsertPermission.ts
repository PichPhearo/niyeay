import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

const CHECK_MS = 1000;

/** Whether the user lets Niyeay put text into other apps. Only macOS asks for that. */
export function useInsertPermission() {
  /** `null` until it is known. */
  const [isAllowed, setIsAllowed] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (isAllowed) {
      return;
    }
    const check = () => {
      invoke<boolean>("can_insert").then(setIsAllowed, (reason: unknown) => setError(String(reason)));
    };
    check();
    // macOS does not tell when the user allows it in the system settings.
    const timer = setInterval(check, CHECK_MS);
    return () => clearInterval(timer);
  }, [isAllowed]);

  /** Shows the place in the system settings. */
  const ask = useCallback(() => {
    setError(null);
    invoke("ask_to_insert").catch((reason: unknown) => setError(String(reason)));
  }, []);

  return { isAllowed, ask, error };
}
