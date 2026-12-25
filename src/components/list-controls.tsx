import type { ReactNode } from "react"
import { useTranslation } from "react-i18next"
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { errorText } from "@/lib/errors"
import { Skeleton } from "@/components/ui/skeleton"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"

/** Card that holds a list: toolbar on top, table, pagination as footer. */
export function ListCard({ children }: { children: ReactNode }) {
  return (
    <div className="overflow-hidden rounded-xl border bg-card [&>[data-slot=pagination]]:border-t [&>[data-slot=pagination]]:bg-subtle [&>[data-slot=pagination]]:px-3.5 [&>[data-slot=pagination]]:py-3">
      {children}
    </div>
  )
}

export function ListToolbar({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center gap-2 border-b p-3.5">
      {children}
    </div>
  )
}

export const PAGE_SIZES = [10, 20, 50, 100] as const

export interface SortState<K extends string> {
  sort: K
  order: "asc" | "desc"
}

/** Header cell that toggles asc/desc; aria-sort tells screen readers the state. */
export function SortableHead<K extends string>({
  field,
  label,
  state,
  onChange,
}: {
  field: K
  label: string
  state: SortState<K>
  onChange: (next: SortState<K>) => void
}) {
  const active = state.sort === field
  const Icon = !active
    ? ArrowUpDownIcon
    : state.order === "asc"
      ? ArrowUpIcon
      : ArrowDownIcon
  return (
    <TableHead
      aria-sort={
        active ? (state.order === "asc" ? "ascending" : "descending") : "none"
      }
    >
      <Button
        variant="ghost"
        size="sm"
        className="-ml-2 h-8"
        onClick={() =>
          onChange({
            sort: field,
            order: active && state.order === "asc" ? "desc" : "asc",
          })
        }
      >
        {label}
        <Icon className="size-3.5 text-muted-foreground" />
      </Button>
    </TableHead>
  )
}

export function TableState({
  colSpan,
  loading,
  empty,
  error,
  emptyText,
}: {
  colSpan: number
  loading: boolean
  empty: boolean
  error?: unknown
  emptyText: string
}) {
  if (error)
    return (
      <TableRow>
        <TableCell colSpan={colSpan} role="alert" className="text-destructive">
          {errorText(error)}
        </TableCell>
      </TableRow>
    )
  if (loading)
    return Array.from({ length: 5 }, (_, i) => (
      <TableRow key={i}>
        <TableCell colSpan={colSpan}>
          <Skeleton className="h-5 w-full" />
        </TableCell>
      </TableRow>
    ))
  if (empty)
    return (
      <TableRow>
        <TableCell colSpan={colSpan} className="text-muted-foreground">
          {emptyText}
        </TableCell>
      </TableRow>
    )
  return null
}

export function Pagination({
  page,
  totalPages,
  total,
  onPageChange,
  pageSize,
  onPageSizeChange,
}: {
  page: number
  totalPages: number
  total?: number
  onPageChange: (page: number) => void
  pageSize?: number
  onPageSizeChange?: (size: number) => void
}) {
  const { t } = useTranslation()
  return (
    <div
      data-slot="pagination"
      className="flex flex-wrap items-center justify-end gap-2"
    >
      <span className="mr-auto text-sm text-muted-foreground">
        {total !== undefined && `${t("common.total", { count: total })} · `}
        {t("common.pageOf", { page, total: Math.max(totalPages, 1) })}
      </span>
      {pageSize !== undefined && onPageSizeChange && (
        <Select
          value={String(pageSize)}
          onValueChange={(v) => onPageSizeChange(Number(v))}
        >
          <SelectTrigger
            size="sm"
            className="w-32"
            aria-label={t("common.rowsPerPage")}
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {PAGE_SIZES.map((n) => (
              <SelectItem key={n} value={String(n)}>
                {t("common.perPage", { count: n })}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
      <Button
        variant="outline"
        size="sm"
        disabled={page <= 1}
        onClick={() => onPageChange(page - 1)}
      >
        {t("common.previous")}
      </Button>
      <Button
        variant="outline"
        size="sm"
        disabled={page >= totalPages}
        onClick={() => onPageChange(page + 1)}
      >
        {t("common.next")}
      </Button>
    </div>
  )
}
