import { useState } from "react"
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { ConfirmAction } from "@/components/confirm-action"
import {
  ListCard,
  ListToolbar,
  Pagination,
  SortableHead,
  TableState,
} from "@/components/list-controls"
import { PageHeader } from "@/components/page"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { NoteDialog } from "@/features/notes/note-dialog"
import { CATEGORIES, DEFAULT_FILTER, notesKey } from "@/features/notes/queries"
import {
  commands,
  type ExportFormat,
  type Note,
  type NoteCategory,
  type NoteFilter,
} from "@/lib/bindings"
import { formatDateTime } from "@/lib/format"
import { useDebounced } from "@/lib/use-debounced"

const ANY = "any"

export function NotesPage({
  creating,
  onCreatingChange,
}: {
  creating: boolean
  onCreatingChange: (open: boolean) => void
}) {
  const { t, i18n } = useTranslation()
  const queryClient = useQueryClient()
  const [filter, setFilter] = useState(DEFAULT_FILTER)
  const [page, setPage] = useState(1)
  const [limit, setLimit] = useState(20)
  const [editing, setEditing] = useState<Note | null>(null)

  const search = useDebounced(filter.search)
  const applied: NoteFilter = { ...filter, search }
  const change = (next: Partial<NoteFilter>) => {
    setFilter((f) => ({ ...f, ...next }))
    setPage(1)
  }

  const notes = useQuery({
    queryKey: [...notesKey, "list", applied, page, limit],
    queryFn: () => commands.listNotes(applied, { page, limit }),
    placeholderData: keepPreviousData,
  })
  const totalPages = notes.data?.meta.totalPages ?? 1
  // Deleting the last row of the last page would leave an empty page.
  if (!notes.isPlaceholderData && totalPages > 0 && page > totalPages)
    setPage(totalPages)

  const refresh = () => queryClient.invalidateQueries({ queryKey: notesKey })
  const remove = useMutation({
    mutationFn: (id: string) => commands.deleteNote(id),
    onSuccess: () => toast.success(t("notes.deleted")),
    onSettled: refresh,
  })
  const restore = useMutation({
    mutationFn: (id: string) => commands.restoreNote(id),
    onSuccess: () => toast.success(t("notes.restored")),
    onSettled: refresh,
  })
  const exporting = useMutation({
    mutationFn: (format: ExportFormat) => commands.exportNotes(applied, format),
    onSuccess: (path) => {
      if (path) toast.success(t("notes.exported", { path }))
    },
  })

  return (
    <>
      <PageHeader
        title={t("notes.title")}
        description={t("notes.description")}
        actions={
          <div className="flex flex-wrap gap-2">
            <Button
              variant="outline"
              disabled={exporting.isPending}
              onClick={() => exporting.mutate("csv")}
            >
              {t("notes.exportCsv")}
            </Button>
            <Button
              variant="outline"
              disabled={exporting.isPending}
              onClick={() => exporting.mutate("xlsx")}
            >
              {t("notes.exportXlsx")}
            </Button>
            <Button onClick={() => onCreatingChange(true)}>
              {t("notes.new")}
            </Button>
          </div>
        }
      />

      <ListCard>
        <ListToolbar>
          <Input
            type="search"
            aria-label={t("notes.searchPlaceholder")}
            placeholder={t("notes.searchPlaceholder")}
            value={filter.search}
            onChange={(e) => change({ search: e.target.value })}
            className="max-w-xs"
          />
          <Select
            value={filter.category ?? ANY}
            onValueChange={(v) =>
              change({ category: v === ANY ? null : (v as NoteCategory) })
            }
          >
            <SelectTrigger
              className="w-44"
              aria-label={t("notes.filterCategory")}
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ANY}>{t("notes.allCategories")}</SelectItem>
              {CATEGORIES.map((c) => (
                <SelectItem key={c} value={c}>
                  {t(`notes.category.${c}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button
            variant={filter.deleted ? "default" : "outline"}
            aria-pressed={filter.deleted}
            onClick={() => change({ deleted: !filter.deleted })}
          >
            {t(filter.deleted ? "notes.showingDeleted" : "notes.showDeleted")}
          </Button>
        </ListToolbar>

        <Table>
          <TableHeader>
            <TableRow>
              <SortableHead
                field="title"
                label={t("notes.field.title")}
                state={filter}
                onChange={change}
              />
              <TableHead>{t("notes.field.category")}</TableHead>
              <SortableHead
                field="createdAt"
                label={t("notes.field.createdAt")}
                state={filter}
                onChange={change}
              />
              <SortableHead
                field="updatedAt"
                label={t("notes.field.updatedAt")}
                state={filter}
                onChange={change}
              />
              <TableHead className="text-right">
                {t("common.actions")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableState
              colSpan={5}
              loading={notes.isPending}
              empty={notes.data?.data.length === 0}
              error={notes.error}
              emptyText={t("notes.empty")}
            />
            {notes.data?.data.map((note) => (
              <TableRow key={note.id}>
                <TableCell className="w-full max-w-0 min-w-60">
                  <div className="flex items-center gap-2">
                    <span className="truncate font-medium">{note.title}</span>
                    {note.isPinned && (
                      <Badge variant="soft">{t("notes.pinnedBadge")}</Badge>
                    )}
                  </div>
                  <p className="truncate text-muted-foreground">
                    {note.content}
                  </p>
                </TableCell>
                <TableCell>
                  <Badge variant="neutral">
                    {t(`notes.category.${note.category}`)}
                  </Badge>
                </TableCell>
                <TableCell>
                  {formatDateTime(note.createdAt, i18n.language)}
                </TableCell>
                <TableCell>
                  {formatDateTime(note.updatedAt, i18n.language)}
                </TableCell>
                <TableCell className="space-x-1 text-right">
                  {note.deletedAt ? (
                    <Button
                      variant="ghost"
                      size="sm"
                      disabled={restore.isPending}
                      onClick={() => restore.mutate(note.id)}
                    >
                      {t("common.restore")}
                    </Button>
                  ) : (
                    <>
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => setEditing(note)}
                      >
                        {t("common.edit")}
                      </Button>
                      <ConfirmAction
                        title={t("notes.deleteTitle", { title: note.title })}
                        description={t("notes.deleteDescription")}
                        confirmLabel={t("common.delete")}
                        onConfirm={() => remove.mutate(note.id)}
                        trigger={
                          <Button
                            variant="ghost"
                            size="sm"
                            disabled={remove.isPending}
                          >
                            {t("common.delete")}
                          </Button>
                        }
                      />
                    </>
                  )}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>

        <Pagination
          page={page}
          totalPages={totalPages}
          total={notes.data?.meta.total}
          onPageChange={setPage}
          pageSize={limit}
          onPageSizeChange={(size) => {
            setLimit(size)
            setPage(1)
          }}
        />
      </ListCard>

      {creating && <NoteDialog onClose={() => onCreatingChange(false)} />}
      {editing && (
        <NoteDialog
          key={editing.id}
          note={editing}
          onClose={() => setEditing(null)}
        />
      )}
    </>
  )
}
