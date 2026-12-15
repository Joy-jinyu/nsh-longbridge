// The gallery's one `Toaster`, at the root of the shell: the Toast page
// changes which toasts show the remaining-time bar. Where the stack is and
// whether toasts show the "×" are the host's, `toast-placement` and
// `toast-close-button-visible` in the gallery's theme.

import { signal } from "nsh";
import { Toaster } from "nsh-longbridge";

/** The `Toaster`'s `timer`: left out (`undefined`), on or off. */
export const toasterTimer = signal<boolean | undefined>(undefined);

export function GalleryToaster() {
  return <Toaster timer={toasterTimer()} />;
}
