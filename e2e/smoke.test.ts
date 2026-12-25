// Drives the real app through tauri-driver (Linux and Windows only). Run with
// `pnpm test:e2e` after `pnpm tauri build --debug --no-bundle`.
import assert from "node:assert/strict"
import { spawn, type ChildProcess } from "node:child_process"
import { mkdtempSync, writeFileSync } from "node:fs"
import { homedir, tmpdir } from "node:os"
import path from "node:path"
import { after, before, test } from "node:test"

const DRIVER = "http://127.0.0.1:4444"
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf"
const windows = process.platform === "win32"
const application = path.resolve(
  import.meta.dirname,
  `../src-tauri/target/debug/rustvite-desktop${windows ? ".exe" : ""}`
)

let driver: ChildProcess
let session = ""

async function call(method: string, url: string, body?: object) {
  const res = await fetch(DRIVER + url, {
    method,
    body: body && JSON.stringify(body),
  })
  const { value } = (await res.json()) as { value: unknown }
  if (!res.ok) throw new Error(`${method} ${url}: ${JSON.stringify(value)}`)
  return value
}

async function until<T>(what: string, attempt: () => Promise<T>, ms = 15_000) {
  const end = Date.now() + ms
  for (;;) {
    try {
      return await attempt()
    } catch (e) {
      if (Date.now() > end) throw new Error(`timed out: ${what}`, { cause: e })
      await new Promise((resolve) => setTimeout(resolve, 200))
    }
  }
}

const find = (xpath: string) =>
  until(xpath, async () => {
    const found = await call("POST", `/session/${session}/element`, {
      using: "xpath",
      value: xpath,
    })
    return (found as Record<string, string>)[ELEMENT]
  })
const click = async (xpath: string) => {
  const id = await find(xpath)
  await until(`click ${xpath}`, () =>
    call("POST", `/session/${session}/element/${id}/click`, {})
  )
}
const type = async (xpath: string, text: string) =>
  call("POST", `/session/${session}/element/${await find(xpath)}/value`, {
    text,
  })
const run = (script: string) =>
  call("POST", `/session/${session}/execute/sync`, { script, args: [] })

async function start() {
  const created = await until("start the app", () =>
    call("POST", "/session", {
      capabilities: {
        alwaysMatch: { "tauri:options": { application } },
      },
    })
  )
  session = (created as { sessionId: string }).sessionId
}
const stop = () => call("DELETE", `/session/${session}`)

before(async () => {
  // An empty profile, so the test never touches real data.
  const home = mkdtempSync(path.join(tmpdir(), "rustvite-e2e-"))
  driver = spawn(path.join(homedir(), ".cargo/bin/tauri-driver"), [], {
    stdio: "inherit",
    env: {
      ...process.env,
      XDG_DATA_HOME: home,
      XDG_CONFIG_HOME: home,
      APPDATA: home,
      LOCALAPPDATA: home,
    },
  })
  await start()
})

after(async () => {
  await stop().catch(() => {})
  driver?.kill()
})

test("a note and the settings survive a restart", async () => {
  await find("//h1[text()='Dasbor']")

  await click("//a[contains(., 'Catatan')]")
  await click("//button[text()='Catatan baru']")
  await type("//input[@id='title']", "Dari e2e")
  await click("//button[text()='Simpan']")
  await find("//td//span[text()='Dari e2e']")

  await click("//button[@aria-label='Ganti tema']")
  const dark = "return document.documentElement.classList.contains('dark')"
  await until("dark theme", async () => assert.equal(await run(dark), true))

  if (process.env.E2E_SCREENSHOT) {
    const png = await call("GET", `/session/${session}/screenshot`)
    writeFileSync(process.env.E2E_SCREENSHOT, String(png), "base64")
  }

  await stop()
  await start()
  await find("//li//span[text()='Dari e2e']")
  await until("saved theme", async () => assert.equal(await run(dark), true))
})

test("a deleted note can be restored", async () => {
  await click("//a[contains(., 'Catatan')]")
  await click("//button[text()='Hapus']")
  await click("//*[@role='alertdialog']//button[text()='Hapus']")
  await find("//td[text()='Tidak ada catatan yang cocok.']")

  await click("//button[text()='Lihat yang dihapus']")
  await click("//button[text()='Pulihkan']")
  await click("//button[text()='Menampilkan yang dihapus']")
  await find("//td//span[text()='Dari e2e']")
})

test("only the listed commands can be called", async () => {
  // A core command that no capability grants.
  const outcome = await call("POST", `/session/${session}/execute/async`, {
    script: `const done = arguments[arguments.length - 1]
      window.__TAURI_INTERNALS__.invoke("plugin:window|create", { options: {} })
        .then(() => done("allowed"), (e) => done(String(e)))`,
    args: [],
  })
  assert.match(String(outcome), /not allowed/)
})
