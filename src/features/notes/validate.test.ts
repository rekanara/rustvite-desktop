import { expect, it } from "vitest"
import { NOTE_LIMITS, type NoteInput } from "@/lib/bindings"
import { validateNote } from "./validate"

const note = (over: Partial<NoteInput>): NoteInput => ({
  title: "a",
  content: "",
  category: "work",
  isPinned: false,
  ...over,
})

it("matches the rules in the Rust service", () => {
  expect(validateNote(note({}))).toEqual({})
  expect(validateNote(note({ title: "   " }))).toEqual({ title: "required" })
  expect(
    validateNote(note({ content: "x".repeat(NOTE_LIMITS.content + 1) }))
  ).toEqual({ content: "tooLong" })
  // An emoji is one character here and in Rust, but two UTF-16 units.
  const emoji = "😀".repeat(NOTE_LIMITS.title)
  expect(validateNote(note({ title: emoji }))).toEqual({})
  expect(validateNote(note({ title: `${emoji}x` }))).toEqual({
    title: "tooLong",
  })
})
