import { useEffect } from "react"
import { Link, Outlet, useRouter } from "@tanstack/react-router"
import { DownloadIcon, MoonIcon, SunIcon } from "lucide-react"
import { useTranslation } from "react-i18next"
import { Button } from "@/components/ui/button"
import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
} from "@/components/ui/sidebar"
import { TooltipProvider } from "@/components/ui/tooltip"
import { useAppInfo } from "@/features/settings/use-app-info"
import { useIsDark, useUpdateSettings } from "@/features/settings/use-settings"
import { AppSidebar } from "@/features/shell/app-sidebar"
import { CommandPalette } from "@/features/shell/command-palette"
import { useUpdateCheck } from "@/features/updates/use-update"
import { events } from "@/lib/bindings"
import { report } from "@/lib/report"

/** Opens the page a native menu item asks for. */
function useNativeNavigation() {
  const router = useRouter()
  useEffect(() => {
    const unlisten = events.navigate.listen(
      ({ payload }) => void router.navigate({ to: payload.to })
    )
    unlisten.catch(report)
    return () => void unlisten.then((stop) => stop()).catch(() => {})
  }, [router])
}

export function AppShell() {
  const { t } = useTranslation()
  const dark = useIsDark()
  const updateSettings = useUpdateSettings()
  const info = useAppInfo()
  const update = useUpdateCheck(info.data?.updaterEnabled ?? false)
  useNativeNavigation()

  return (
    <TooltipProvider>
      <SidebarProvider
        style={{ "--sidebar-width": "15rem" } as React.CSSProperties}
      >
        <AppSidebar />
        <SidebarInset className="min-w-0 bg-canvas">
          <header className="sticky top-0 z-10 flex h-16 shrink-0 items-center gap-2.5 border-b bg-background px-4 md:px-7">
            <SidebarTrigger className="md:hidden" />
            <CommandPalette />
            <div className="ml-auto" />
            {update.data && (
              <Button asChild variant="outline">
                <Link to="/settings">
                  <DownloadIcon />
                  {t("update.available", { version: update.data.version })}
                </Link>
              </Button>
            )}
            <Button
              variant="outline"
              size="icon"
              aria-label={t("common.toggleTheme")}
              onClick={() => updateSettings({ theme: dark ? "light" : "dark" })}
            >
              {dark ? <SunIcon /> : <MoonIcon />}
            </Button>
          </header>
          <main className="flex flex-1 flex-col gap-4 px-4 pt-5 pb-8 md:px-7">
            <Outlet />
          </main>
        </SidebarInset>
      </SidebarProvider>
    </TooltipProvider>
  )
}
