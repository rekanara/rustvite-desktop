import { useQuery } from "@tanstack/react-query"
import { Link } from "@tanstack/react-router"
import { useTranslation } from "react-i18next"
import { PageHeader } from "@/components/page"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { DEFAULT_FILTER, notesKey } from "@/features/notes/queries"
import { commands } from "@/lib/bindings"
import { errorText } from "@/lib/errors"
import { formatDateTime } from "@/lib/format"

const RECENT = 5

function Kpi({
  label,
  value,
  note,
}: {
  label: string
  value: number | undefined
  note: string
}) {
  const { i18n } = useTranslation()
  return (
    <Card className="gap-1.5 px-5">
      <p className="text-sm text-muted-foreground">{label}</p>
      {value === undefined ? (
        <Skeleton className="h-7 w-16" />
      ) : (
        <p className="truncate text-kpi">
          {value.toLocaleString(i18n.language)}
        </p>
      )}
      <p className="text-xs text-subtle-foreground">{note}</p>
    </Card>
  )
}

export function DashboardPage() {
  const { t, i18n } = useTranslation()
  const stats = useQuery({
    queryKey: [...notesKey, "stats"],
    queryFn: () => commands.noteStats(),
  })
  const recent = useQuery({
    queryKey: [...notesKey, "recent"],
    queryFn: () =>
      commands.listNotes(DEFAULT_FILTER, { page: 1, limit: RECENT }),
  })
  const error = stats.error ?? recent.error

  return (
    <>
      <PageHeader
        title={t("dashboard.title")}
        description={t("dashboard.description")}
      />
      {error && (
        <p role="alert" className="text-sm text-destructive">
          {errorText(error)}
        </p>
      )}
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Kpi
          label={t("dashboard.total")}
          value={stats.data?.total}
          note={t("dashboard.totalNote")}
        />
        <Kpi
          label={t("dashboard.pinned")}
          value={stats.data?.pinned}
          note={t("dashboard.pinnedNote")}
        />
        <Kpi
          label={t("dashboard.thisWeek")}
          value={stats.data?.createdThisWeek}
          note={t("dashboard.thisWeekNote")}
        />
        <Kpi
          label={t("dashboard.deleted")}
          value={stats.data?.deleted}
          note={t("dashboard.deletedNote")}
        />
      </div>

      <Card className="gap-0 py-0">
        <CardHeader className="border-b py-3.5 [.border-b]:pb-3.5">
          <div className="flex items-center justify-between gap-4">
            <div>
              <CardTitle>{t("dashboard.recent")}</CardTitle>
              <CardDescription>
                {t("dashboard.recentDescription")}
              </CardDescription>
            </div>
            <Button asChild variant="link">
              <Link to="/notes">{t("dashboard.viewAll")}</Link>
            </Button>
          </div>
        </CardHeader>
        <CardContent className="px-0">
          {recent.isPending && <Skeleton className="m-5 h-16" />}
          {recent.data?.data.length === 0 && (
            <p className="p-5 text-sm text-muted-foreground">
              {t("dashboard.empty")}
            </p>
          )}
          <ul className="divide-y">
            {recent.data?.data.map((note) => (
              <li
                key={note.id}
                className="flex items-start justify-between gap-4 px-5 py-3"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="truncate text-sm font-semibold">
                      {note.title}
                    </span>
                    {note.isPinned && (
                      <Badge variant="soft">{t("notes.pinnedBadge")}</Badge>
                    )}
                  </div>
                  <p className="truncate text-sm text-muted-foreground">
                    {note.content}
                  </p>
                </div>
                <time
                  dateTime={note.updatedAt}
                  className="shrink-0 text-xs text-muted-foreground"
                >
                  {formatDateTime(note.updatedAt, i18n.language)}
                </time>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
    </>
  )
}
