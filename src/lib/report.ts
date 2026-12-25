import { commands } from "@/lib/bindings"

/** Writes an unexpected frontend error to the log file. Never throws. */
export function report(error: unknown) {
  const text =
    error instanceof Error
      ? `${error.name}: ${error.message}\n${error.stack ?? ""}`
      : JSON.stringify(error)
  commands.reportFrontendError(text ?? String(error)).catch(() => {})
}
