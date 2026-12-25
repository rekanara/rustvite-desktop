import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { QueryClientProvider } from "@tanstack/react-query"
import { RouterProvider } from "@tanstack/react-router"

import "./styles/globals.css"
import "./styles/theme.css"
import { applySettings, settingsKey } from "@/features/settings/use-settings"
import { commands } from "@/lib/bindings"
import "@/lib/i18n"
import { queryClient } from "@/lib/query-client"
import { report } from "@/lib/report"
import { router } from "./router"

window.addEventListener("error", (e) => report(e.error ?? e.message))
window.addEventListener("unhandledrejection", (e) => report(e.reason))

// Load the settings first, so the first paint has the right theme and language.
// If the database is unusable the root route shows the recovery page instead.
try {
  const settings = await commands.getSettings()
  queryClient.setQueryData(settingsKey, settings)
  applySettings(settings)
} catch {
  applySettings({ theme: "system", language: "id" })
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  </StrictMode>
)
