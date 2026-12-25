import { expect, it } from "vitest"
import en from "./en.json"
import id from "./id.json"

function entries(node: object, prefix = ""): [string, string][] {
  return Object.entries(node).flatMap(([key, value]) =>
    typeof value === "string"
      ? [[prefix + key, value] as [string, string]]
      : entries(value, `${prefix}${key}.`)
  )
}
const placeholders = (s: string) => (s.match(/{{\w+}}/g) ?? []).sort()

it("has the same keys and placeholders in every language", () => {
  const english = new Map(entries(en))
  const indonesian = entries(id)
  expect(indonesian.map(([k]) => k).sort()).toEqual([...english.keys()].sort())
  for (const [key, value] of indonesian) {
    expect(value, key).not.toBe("")
    expect(placeholders(english.get(key)!), key).toEqual(placeholders(value))
  }
})
