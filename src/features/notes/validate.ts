import { NOTE_LIMITS, type FieldRule, type NoteInput } from "@/lib/bindings"

export type NoteErrors = Partial<Record<"title" | "content", FieldRule>>

/** The same rules as `validate` in src-tauri/src/notes/service.rs. */
export function validateNote(input: NoteInput): NoteErrors {
  const errors: NoteErrors = {}
  const title = input.title.trim()
  if (!title) errors.title = "required"
  // Count characters like Rust does, not UTF-16 units.
  if ([...title].length > NOTE_LIMITS.title) errors.title = "tooLong"
  if ([...input.content].length > NOTE_LIMITS.content)
    errors.content = "tooLong"
  return errors
}
