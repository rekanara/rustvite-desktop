import { useEffect, type ReactNode } from "react"
import {
  createRootRoute,
  Link,
  useRouter,
  type ErrorComponentProps,
} from "@tanstack/react-router"
import { useTranslation } from "react-i18next"
import { Button } from "@/components/ui/button"
import { Toaster } from "@/components/ui/sonner"
import { AppShell } from "@/features/shell/app-shell"
import { RecoveryPage } from "@/features/settings/recovery-page"
import { useAppInfo } from "@/features/settings/use-app-info"
import {
  applySettings,
  useIsDark,
  useSettings,
} from "@/features/settings/use-settings"
import { report } from "@/lib/report"

function Fallback({
  title,
  detail,
  action,
}: {
  title: string
  detail: string
  action: ReactNode
}) {
  return (
    <div className="grid flex-1 place-items-center p-6 text-center">
      <div className="grid gap-3">
        <h1 className="text-page">{title}</h1>
        <p className="text-sm text-muted-foreground">{detail}</p>
        <div>{action}</div>
      </div>
    </div>
  )
}

function RootLayout() {
  const settings = useSettings()
  const dark = useIsDark()
  const info = useAppInfo()

  useEffect(() => applySettings(settings), [settings, dark])

  return (
    <>
      {info.data?.databaseError ? (
        <RecoveryPage reason={info.data.databaseError} />
      ) : (
        <AppShell />
      )}
      <Toaster
        theme={dark ? "dark" : "light"}
        richColors
        position="bottom-right"
      />
    </>
  )
}

function NotFound() {
  const { t } = useTranslation()
  return (
    <Fallback
      title={t("fallback.notFoundTitle")}
      detail={t("fallback.notFoundDescription")}
      action={
        <Button asChild>
          <Link to="/">{t("fallback.goHome")}</Link>
        </Button>
      }
    />
  )
}

function Crash({ error, reset }: ErrorComponentProps) {
  const { t } = useTranslation()
  const router = useRouter()
  useEffect(() => report(error), [error])
  return (
    <Fallback
      title={t("fallback.errorTitle")}
      detail={t("fallback.errorDescription")}
      action={
        <Button
          onClick={() => {
            reset()
            void router.invalidate()
          }}
        >
          {t("common.retry")}
        </Button>
      }
    />
  )
}

export const Route = createRootRoute({
  component: RootLayout,
  notFoundComponent: NotFound,
  errorComponent: Crash,
})
