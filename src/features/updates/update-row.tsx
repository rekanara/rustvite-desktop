import { useTranslation } from "react-i18next"
import { Button } from "@/components/ui/button"
import { useInstallUpdate, useUpdateCheck } from "@/features/updates/use-update"
import { errorText } from "@/lib/errors"

export function UpdateRow({
  version,
  enabled,
}: {
  version: string
  enabled: boolean
}) {
  const { t } = useTranslation()
  const check = useUpdateCheck(enabled)
  const { install, percent } = useInstallUpdate()

  return (
    <div className="grid justify-items-start gap-2">
      <span className="text-sm font-semibold">{version}</span>
      {!enabled ? (
        <p className="text-sm text-muted-foreground">
          {t("settings.updatesDisabled")}
        </p>
      ) : check.data ? (
        <>
          <p className="text-sm">
            {t("update.available", { version: check.data.version })}
          </p>
          {check.data.notes && (
            <p className="max-h-40 overflow-y-auto text-sm whitespace-pre-wrap text-muted-foreground">
              {check.data.notes}
            </p>
          )}
          <Button disabled={install.isPending} onClick={() => install.mutate()}>
            {!install.isPending
              ? t("update.install")
              : percent === null
                ? t("update.installing")
                : t("update.installingPercent", { percent })}
          </Button>
        </>
      ) : (
        <>
          {!check.isFetching && (
            <p
              role={check.error ? "alert" : undefined}
              className="text-sm text-muted-foreground"
            >
              {check.error ? errorText(check.error) : t("settings.upToDate")}
            </p>
          )}
          <Button
            variant="outline"
            disabled={check.isFetching}
            onClick={() => void check.refetch()}
          >
            {check.isFetching
              ? t("settings.checking")
              : t("settings.checkUpdate")}
          </Button>
        </>
      )}
    </div>
  )
}
