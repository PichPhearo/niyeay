import type { Texts } from "../language/texts";

const MEGABYTE = 1_000_000;

/** Whole megabytes, such as `424 MB`. */
export function megabytes(bytes: number): string {
  return `${Math.round(bytes / MEGABYTE)} MB`;
}

/** How much is done, such as `12 of 424 MB`. Only full when everything is there. */
export function progressText(done: number, all: number, { t }: Texts): string {
  return t("{done} of {all}", { done: Math.floor(done / MEGABYTE), all: megabytes(all) });
}
