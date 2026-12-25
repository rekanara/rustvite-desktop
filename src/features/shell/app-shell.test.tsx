import { act } from "react"
import { expect, it, vi } from "vitest"
import { events, type Settings } from "@/lib/bindings"
import { button, click, renderApp, text, waitFor } from "@/test-utils"

const isDark = () => document.documentElement.classList.contains("dark")

it("opens on the dashboard with live numbers", async () => {
  await renderApp("/")
  await waitFor(() => expect(text()).toContain("Total catatan7"))
  expect(text()).toContain("Belanja")
})

it("switches theme at once and saves it", async () => {
  const { argsOf } = await renderApp("/")
  await waitFor(() => expect(text()).toContain("Belanja"))
  expect(isDark()).toBe(false)
  await click(button("Ganti tema"))
  await waitFor(() => expect(isDark()).toBe(true))
  expect(argsOf("updateSettings")).toEqual([
    { settings: { theme: "dark", language: "id" } },
  ])
})

it("goes back to the old theme when saving fails", async () => {
  await renderApp("/", {
    updateSettings: () =>
      Promise.reject({ code: "INTERNAL_ERROR", message: "", fields: [] }),
  })
  await waitFor(() => expect(text()).toContain("Belanja"))
  await click(button("Ganti tema"))
  await waitFor(() => expect(text()).toContain("Terjadi kesalahan."))
  expect(isDark()).toBe(false)
})

it("uses the saved language", async () => {
  const getSettings = (): Settings => ({ theme: "light", language: "en" })
  await renderApp("/settings", { getSettings })
  await waitFor(() => expect(text()).toContain("Data folder"))
  expect(document.documentElement.lang).toBe("en")
  expect(text()).toContain("1.2.3")
})

it("runs commands from the palette (Ctrl+K)", async () => {
  const { router } = await renderApp("/")
  await act(async () => {
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "k", ctrlKey: true })
    )
  })
  const item = [...document.querySelectorAll("[cmdk-item]")].find((i) =>
    i.textContent?.includes("Buat catatan")
  )!
  await click(item)
  await waitFor(() =>
    expect(document.querySelector("#note-form")).not.toBeNull()
  )
  expect(router.state.location.pathname).toBe("/notes")
})

it("follows the native menu", async () => {
  const { router } = await renderApp("/")
  await act(() => events.navigate.emit({ to: "/settings" }))
  await waitFor(() => expect(router.state.location.pathname).toBe("/settings"))
})

it("offers a restore when the database cannot be opened", async () => {
  const restoreDatabase = vi.fn(() => null)
  let broken = true
  await renderApp("/", {
    restoreDatabase: () => {
      broken = false
      return restoreDatabase()
    },
    appInfo: () => ({
      version: "1.2.3",
      dataDir: "/data",
      logDir: "/logs",
      updaterEnabled: false,
      databaseError: broken ? "DATABASE_UNAVAILABLE" : null,
    }),
  })
  await waitFor(() => expect(text()).toContain("Database tidak bisa dibuka"))
  await click(button("Pulihkan dari cadangan"))
  // Back to the app once the database works again.
  await waitFor(() => expect(text()).toContain("Total catatan"))
})
