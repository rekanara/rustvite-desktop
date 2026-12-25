import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import en from "@/locales/en.json"
import id from "@/locales/id.json"

declare module "i18next" {
  // Makes a missing or misspelled key a type error.
  interface CustomTypeOptions {
    resources: { translation: typeof id }
  }
}

void i18n.use(initReactI18next).init({
  resources: { id: { translation: id }, en: { translation: en } },
  lng: "id",
  fallbackLng: "id",
  // React already escapes.
  interpolation: { escapeValue: false },
})

i18n.on("languageChanged", (language) => {
  document.documentElement.lang = language
})

export default i18n
