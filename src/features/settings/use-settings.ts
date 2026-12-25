import { useSyncExternalStore } from "react"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { commands, type Settings, type Theme } from "@/lib/bindings"
import i18n from "@/lib/i18n"

export const settingsKey = ["settings"] as const

const DEFAULTS: Settings = { theme: "system", language: "id" }

const darkQuery = window.matchMedia("(prefers-color-scheme: dark)")

function subscribe(onChange: () => void) {
  darkQuery.addEventListener("change", onChange)
  return () => darkQuery.removeEventListener("change", onChange)
}

/** Resolves "system" and follows it while the app is open. */
export function useIsDark() {
  const systemDark = useSyncExternalStore(subscribe, () => darkQuery.matches)
  const { theme } = useSettings()
  return theme === "system" ? systemDark : theme === "dark"
}

/** Puts the settings on the page. Also called before the first render. */
export function applySettings(settings: Settings) {
  applyTheme(settings.theme)
  if (i18n.language !== settings.language)
    void i18n.changeLanguage(settings.language)
}

export function applyTheme(theme: Theme) {
  const dark = theme === "system" ? darkQuery.matches : theme === "dark"
  document.documentElement.classList.toggle("dark", dark)
}

/** Defaults while loading, or when the database cannot be read. */
export function useSettings(): Settings {
  const { data } = useQuery({
    queryKey: settingsKey,
    queryFn: () => commands.getSettings(),
  })
  return data ?? DEFAULTS
}

/** Applies at once, then saves; puts the old value back if saving fails. */
export function useUpdateSettings() {
  const queryClient = useQueryClient()
  const current = useSettings()
  const { mutate } = useMutation({
    // One at a time, so quick changes are saved in the order they were made.
    scope: { id: "settings" },
    mutationFn: (next: Settings) => commands.updateSettings(next),
    onMutate: (next) => {
      queryClient.setQueryData(settingsKey, next)
      return { previous: current }
    },
    onError: (_error, _next, context) => {
      if (context) queryClient.setQueryData(settingsKey, context.previous)
    },
  })
  return (change: Partial<Settings>) => mutate({ ...current, ...change })
}
