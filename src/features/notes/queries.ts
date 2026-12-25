import type { NoteCategory, NoteFilter } from "@/lib/bindings"

/** Prefix of every notes query: invalidate it after any change. */
export const notesKey = ["notes"] as const

export const CATEGORIES: NoteCategory[] = ["personal", "work", "idea"]

export const DEFAULT_FILTER: NoteFilter = {
  search: "",
  category: null,
  deleted: false,
  sort: "updatedAt",
  order: "desc",
}
