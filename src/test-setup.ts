import { afterEach, beforeEach } from "vitest"
import { clearMocks } from "@tauri-apps/api/mocks"
import i18n from "@/lib/i18n"

// Lets React's act() flush effects.
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true })

beforeEach(() => i18n.changeLanguage("id"))
afterEach(() => {
  clearMocks()
  document.body.replaceChildren()
})
