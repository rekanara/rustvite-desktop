import type { ReactNode } from "react"
import { useMutation } from "@tanstack/react-query"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { ConfirmAction } from "@/components/confirm-action"
import { PageHeader } from "@/components/page"
import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { UpdateRow } from "@/features/updates/update-row"
import { useAppInfo } from "@/features/settings/use-app-info"
import { useRestore } from "@/features/settings/use-restore"
import {
  useSettings,
  useUpdateSettings,
} from "@/features/settings/use-settings"
import { commands, type Language, type Theme } from "@/lib/bindings"
import { errorText } from "@/lib/errors"

export function SettingsPage() {
  const { t } = useTranslation()
  const info = useAppInfo()
  const settings = useSettings()
  const update = useUpdateSettings()
  const restore = useRestore()
  const openFolder = useMutation({
    mutationFn: () => commands.openDataFolder(),
  })
  const backup = useMutation({
    mutationFn: () => commands.backupDatabase(),
    onSuccess: (path) => {
      if (path) toast.success(t("settings.backupDone", { path }))
    },
  })

  return (
    <>
      <PageHeader
        title={t("settings.title")}
        description={t("settings.description")}
      />

      <Section
        title={t("settings.appearance")}
        description={t("settings.appearanceDescription")}
      >
        <Row
          label={t("settings.theme")}
          hint={t("settings.themeHint")}
          htmlFor="theme"
        >
          <Select
            value={settings.theme}
            onValueChange={(theme: Theme) => update({ theme })}
          >
            <SelectTrigger id="theme" className="w-48">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="system">
                {t("settings.themeSystem")}
              </SelectItem>
              <SelectItem value="light">{t("settings.themeLight")}</SelectItem>
              <SelectItem value="dark">{t("settings.themeDark")}</SelectItem>
            </SelectContent>
          </Select>
        </Row>
        <Row
          label={t("settings.language")}
          hint={t("settings.languageHint")}
          htmlFor="language"
        >
          <Select
            value={settings.language}
            onValueChange={(language: Language) => update({ language })}
          >
            <SelectTrigger id="language" className="w-48">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {/* Each language is written in its own language. */}
              <SelectItem value="id">Bahasa Indonesia</SelectItem>
              <SelectItem value="en">English</SelectItem>
            </SelectContent>
          </Select>
        </Row>
      </Section>

      <Section
        title={t("settings.data")}
        description={t("settings.dataDescription")}
      >
        {info.error && (
          <p role="alert" className="py-4 text-sm text-destructive">
            {errorText(info.error)}
          </p>
        )}
        <Row
          label={t("settings.dataFolder")}
          hint={t("settings.dataFolderHint")}
        >
          <Path value={info.data?.dataDir} />
          <Button
            variant="outline"
            size="sm"
            className="mt-2"
            disabled={openFolder.isPending}
            onClick={() => openFolder.mutate()}
          >
            {t("settings.openFolder")}
          </Button>
        </Row>
        <Row label={t("settings.logFolder")} hint={t("settings.logFolderHint")}>
          <Path value={info.data?.logDir} />
        </Row>
        <Row label={t("settings.backup")} hint={t("settings.backupHint")}>
          <Button
            variant="outline"
            disabled={backup.isPending}
            onClick={() => backup.mutate()}
          >
            {t("settings.backupButton")}
          </Button>
        </Row>
        <Row label={t("settings.restore")} hint={t("settings.restoreHint")}>
          <ConfirmAction
            title={t("settings.restoreTitle")}
            description={t("settings.restoreDescription")}
            confirmLabel={t("settings.restoreConfirm")}
            onConfirm={() => restore.mutate()}
            trigger={
              <Button variant="outline" disabled={restore.isPending}>
                {t("settings.restoreButton")}
              </Button>
            }
          />
        </Row>
      </Section>

      <Section
        title={t("settings.updates")}
        description={t("settings.updatesDescription")}
      >
        <Row label={t("settings.version")} hint={t("settings.versionHint")}>
          {info.data && (
            <UpdateRow
              version={info.data.version}
              enabled={info.data.updaterEnabled}
            />
          )}
        </Row>
      </Section>
    </>
  )
}

function Section({
  title,
  description,
  children,
}: {
  title: string
  description: string
  children: ReactNode
}) {
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b py-4 [.border-b]:pb-4">
        <CardTitle>{title}</CardTitle>
        <CardDescription>{description}</CardDescription>
      </CardHeader>
      <CardContent className="py-1">{children}</CardContent>
    </Card>
  )
}

function Row({
  label,
  hint,
  htmlFor,
  children,
}: {
  label: string
  hint: string
  htmlFor?: string
  children: ReactNode
}) {
  return (
    <div className="grid gap-2 border-t py-4 first:border-t-0 md:grid-cols-[minmax(0,15rem)_minmax(0,1fr)] md:gap-6">
      <div className="grid content-start gap-0.5">
        <Label htmlFor={htmlFor} className="text-sm font-semibold">
          {label}
        </Label>
        <p className="text-xs text-muted-foreground">{hint}</p>
      </div>
      <div className="max-w-xl min-w-0">{children}</div>
    </div>
  )
}

function Path({ value = "…" }: { value?: string }) {
  return (
    <code className="block rounded-md border bg-subtle px-2.5 py-1.5 font-mono text-xs break-all select-text">
      {value}
    </code>
  )
}
