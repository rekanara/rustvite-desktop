import type { CommandError } from "@/lib/bindings"
import i18n from "@/lib/i18n"

/** Commands reject with `CommandError`; anything else is a bug or an IPC failure. */
export function isCommandError(e: unknown): e is CommandError {
  return typeof e === "object" && e !== null && "code" in e && "fields" in e
}

/** What to show the user, in their language. */
export function errorText(e: unknown): string {
  return i18n.t(`errors.${isCommandError(e) ? e.code : "INTERNAL_ERROR"}`)
}
