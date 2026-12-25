export function formatDateTime(iso: string, language: string) {
  return new Date(iso).toLocaleString(language, {
    dateStyle: "medium",
    timeStyle: "short",
  })
}

export const isMac = navigator.userAgent.includes("Mac")
