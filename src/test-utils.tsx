import { act } from "react"
import { QueryClientProvider } from "@tanstack/react-query"
import {
  createMemoryHistory,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router"
import { createRoot, type Root } from "react-dom/client"
import { afterEach } from "vitest"
import {
  mockCommands,
  type MockCommandHandlers,
  type Note,
} from "@/lib/bindings"
import { createQueryClient } from "@/lib/query-client"
import { routeTree } from "@/routeTree.gen"

export function makeNote(over: Partial<Note> = {}): Note {
  return {
    id: "0190b8a0-0000-7000-8000-000000000001",
    title: "Belanja",
    content: "Kopi",
    category: "personal",
    isPinned: false,
    createdAt: "2026-01-02T03:04:05.000Z",
    updatedAt: "2026-01-02T03:04:05.000Z",
    deletedAt: null,
    ...over,
  }
}

export const pageOf = (data: Note[], total = data.length) => ({
  data,
  meta: { total, page: 1, limit: 20, totalPages: Math.ceil(total / 20) },
})

const DEFAULT_HANDLERS: Partial<MockCommandHandlers> = {
  appInfo: () => ({
    version: "1.2.3",
    dataDir: "/data",
    logDir: "/logs",
    updaterEnabled: false,
    databaseError: null,
  }),
  getSettings: () => ({ theme: "light", language: "id" }),
  updateSettings: ({ settings }) => settings,
  listNotes: () => pageOf([makeNote()]),
  noteStats: () => ({ total: 7, pinned: 2, createdThisWeek: 3, deleted: 1 }),
  reportFrontendError: () => {},
}

let root: Root | undefined
afterEach(async () => {
  await act(async () => root?.unmount())
  root = undefined
})

/** Renders the real app at `path`, with only the Rust side mocked. */
export async function renderApp(
  path: string,
  handlers: Partial<MockCommandHandlers> = {}
) {
  const ipc = mockCommands({ ...DEFAULT_HANDLERS, ...handlers })
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: [path] }),
  })
  const host = document.createElement("div")
  document.body.append(host)
  await act(async () => {
    root = createRoot(host)
    root.render(
      <QueryClientProvider client={createQueryClient()}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    )
  })
  return {
    router,
    argsOf: (command: keyof MockCommandHandlers) =>
      ipc.calls.filter((c) => c.command === command).map((c) => c.args),
  }
}

export const text = () => document.body.textContent ?? ""

export function button(name: string) {
  const found = [...document.querySelectorAll("button")].find(
    (b) => b.textContent === name || b.getAttribute("aria-label") === name
  )
  if (!found) throw new Error(`no button "${name}"`)
  return found
}

export async function click(el: Element) {
  await act(async () => {
    el.dispatchEvent(new MouseEvent("click", { bubbles: true }))
  })
}

export async function submit(form: HTMLFormElement) {
  await act(async () => {
    form.dispatchEvent(
      new SubmitEvent("submit", { bubbles: true, cancelable: true })
    )
  })
}

/** Retries until `check` stops throwing, letting React update in between. */
export async function waitFor(check: () => void, ms = 1000) {
  const end = Date.now() + ms
  for (;;) {
    try {
      return check()
    } catch (e) {
      if (Date.now() > end) throw e
      await act(() => new Promise<void>((resolve) => setTimeout(resolve, 10)))
    }
  }
}
