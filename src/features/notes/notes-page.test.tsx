import { act } from "react"
import { expect, it, vi } from "vitest"
import type { CommandError } from "@/lib/bindings"
import {
  button,
  click,
  makeNote,
  pageOf,
  renderApp,
  submit,
  text,
  waitFor,
} from "@/test-utils"

const form = () => document.querySelector<HTMLFormElement>("#note-form")!

it("creates a note, after checking it", async () => {
  const createNote = vi.fn(({ input }) => makeNote(input))
  const { argsOf } = await renderApp("/notes", { createNote })
  await waitFor(() => expect(text()).toContain("Belanja"))

  await click(button("Catatan baru"))
  await submit(form())
  expect(text()).toContain("Wajib diisi.")
  expect(createNote).not.toHaveBeenCalled()

  form().querySelector<HTMLInputElement>("#title")!.value = "Rapat"
  const listed = argsOf("listNotes").length
  await submit(form())
  await waitFor(() => expect(form()).toBeNull())
  expect(createNote.mock.calls[0]![0].input).toMatchObject({
    title: "Rapat",
    category: "personal",
    isPinned: false,
  })
  // The list reloads.
  expect(argsOf("listNotes").length).toBeGreaterThan(listed)
})

it("shows field errors that come from Rust and keeps the form open", async () => {
  const error: CommandError = {
    code: "VALIDATION_ERROR",
    message: "Validation failed",
    fields: [{ field: "title", rule: "tooLong" }],
  }
  await renderApp("/notes?new=true", {
    createNote: () => Promise.reject(error),
  })
  await waitFor(() => expect(form()).not.toBeNull())
  form().querySelector<HTMLInputElement>("#title")!.value = "x"
  await submit(form())
  await waitFor(() => expect(text()).toContain("Maksimal 200 karakter."))
})

it("deletes only after confirmation", async () => {
  const deleteNote = vi.fn(() => null)
  await renderApp("/notes", { deleteNote })
  await waitFor(() => expect(text()).toContain("Belanja"))
  await click(button("Hapus"))
  expect(deleteNote).not.toHaveBeenCalled()
  const dialog = document.querySelector("[role=alertdialog]")!
  await click(
    [...dialog.querySelectorAll("button")].find(
      (b) => b.textContent === "Hapus"
    )!
  )
  await waitFor(() =>
    expect(deleteNote).toHaveBeenCalledWith({ id: makeNote().id })
  )
})

it("lists deleted notes and restores them", async () => {
  const restoreNote = vi.fn(() => null)
  const { argsOf } = await renderApp("/notes", {
    restoreNote,
    listNotes: ({ filter }) =>
      pageOf(
        filter.deleted
          ? [makeNote({ title: "Lama", deletedAt: "2026-01-03T00:00:00.000Z" })]
          : []
      ),
  })
  await waitFor(() => expect(text()).toContain("Tidak ada catatan yang cocok."))
  await click(button("Lihat yang dihapus"))
  await waitFor(() => expect(text()).toContain("Lama"))
  expect(argsOf("listNotes").at(-1)).toMatchObject({
    filter: { deleted: true },
    page: { page: 1, limit: 20 },
  })
  await click(button("Pulihkan"))
  await waitFor(() => expect(restoreNote).toHaveBeenCalled())
})

it("searches once typing stops and shows a translated error", async () => {
  const { argsOf } = await renderApp("/notes", {
    listNotes: ({ filter }) => {
      if (filter.search)
        throw { code: "INTERNAL_ERROR", message: "x", fields: [] }
      return pageOf([makeNote()])
    },
  })
  await waitFor(() => expect(text()).toContain("Belanja"))
  const input = document.querySelector<HTMLInputElement>("input[type=search]")!
  await act(async () => {
    // React tracks the value through the native setter.
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value"
    )!.set!.call(input, "kopi")
    input.dispatchEvent(new Event("input", { bubbles: true }))
  })
  await waitFor(() =>
    expect(argsOf("listNotes").at(-1)).toMatchObject({
      filter: { search: "kopi" },
    })
  )
  await waitFor(() => expect(text()).toContain("Terjadi kesalahan."))
})
