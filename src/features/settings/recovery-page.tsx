import { useMutation } from "@tanstack/react-query"
import { useTranslation } from "react-i18next"
import { AppLogo } from "@/components/app-logo"
import { Button } from "@/components/ui/button"
import { commands, type ErrorCode } from "@/lib/bindings"
import { useRestore } from "@/features/settings/use-restore"

/** Shown instead of the app when the database cannot be opened. */
export function RecoveryPage({ reason }: { reason: ErrorCode }) {
  const { t } = useTranslation()
  const restore = useRestore()
  const openFolder = useMutation({
    mutationFn: () => commands.openDataFolder(),
  })
  return (
    <main className="grid min-h-svh place-items-center bg-canvas p-6 text-center">
      <div className="grid max-w-md justify-items-center gap-3">
        <AppLogo className="size-10" />
        <h1 className="text-page">{t("recovery.title")}</h1>
        <p className="text-sm text-muted-foreground">
          {t(
            reason === "DATABASE_TOO_NEW"
              ? "recovery.tooNew"
              : "recovery.unavailable"
          )}
        </p>
        <div className="mt-2 flex flex-wrap justify-center gap-2">
          <Button disabled={restore.isPending} onClick={() => restore.mutate()}>
            {t("settings.restoreButton")}
          </Button>
          <Button variant="outline" onClick={() => openFolder.mutate()}>
            {t("settings.openFolder")}
          </Button>
        </div>
      </div>
    </main>
  )
}
