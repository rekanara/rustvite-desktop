import { useEffect, useState } from "react"
import { useNavigate } from "@tanstack/react-router"
import {
  MonitorIcon,
  MoonIcon,
  PlusIcon,
  SearchIcon,
  SunIcon,
} from "lucide-react"
import { useTranslation } from "react-i18next"
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { useUpdateSettings } from "@/features/settings/use-settings"
import { NAV_GROUPS } from "@/features/shell/nav"
import { isMac } from "@/lib/format"

/** Jump to a page or run a command (Ctrl/⌘ K). */
export function CommandPalette() {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const navigate = useNavigate()
  const updateSettings = useUpdateSettings()

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() === "k" && (e.metaKey || e.ctrlKey)) {
        e.preventDefault()
        setOpen((o) => !o)
      }
    }
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  }, [])

  const run = (action: () => unknown) => () => {
    setOpen(false)
    void action()
  }

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="flex h-9 max-w-[480px] min-w-0 flex-1 items-center gap-2.5 rounded-md border border-input bg-background px-3 text-sm text-muted-foreground outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50"
      >
        <SearchIcon className="size-4 shrink-0" />
        <span className="truncate">{t("palette.placeholder")}</span>
        <kbd className="ml-auto hidden rounded-sm border bg-subtle px-1.5 font-sans text-2xs text-subtle-foreground sm:inline">
          {isMac ? "⌘ K" : "Ctrl K"}
        </kbd>
      </button>
      <CommandDialog
        open={open}
        onOpenChange={setOpen}
        title={t("palette.placeholder")}
        description={t("palette.description")}
      >
        <Command>
          <CommandInput placeholder={t("palette.placeholder")} />
          <CommandList>
            <CommandEmpty>{t("palette.empty")}</CommandEmpty>
            {NAV_GROUPS.map((group) => (
              <CommandGroup key={group.label} heading={t(group.label)}>
                {group.items.map((item) => (
                  <CommandItem
                    key={item.to}
                    value={t(item.title)}
                    onSelect={run(() => navigate({ to: item.to }))}
                  >
                    {item.icon}
                    {t(item.title)}
                  </CommandItem>
                ))}
              </CommandGroup>
            ))}
            <CommandGroup heading={t("palette.actions")}>
              <CommandItem
                onSelect={run(() =>
                  navigate({ to: "/notes", search: { new: true } })
                )}
              >
                <PlusIcon />
                {t("palette.newNote")}
              </CommandItem>
              <CommandItem
                onSelect={run(() => updateSettings({ theme: "light" }))}
              >
                <SunIcon />
                {t("palette.themeLight")}
              </CommandItem>
              <CommandItem
                onSelect={run(() => updateSettings({ theme: "dark" }))}
              >
                <MoonIcon />
                {t("palette.themeDark")}
              </CommandItem>
              <CommandItem
                onSelect={run(() => updateSettings({ theme: "system" }))}
              >
                <MonitorIcon />
                {t("palette.themeSystem")}
              </CommandItem>
            </CommandGroup>
          </CommandList>
        </Command>
      </CommandDialog>
    </>
  )
}
