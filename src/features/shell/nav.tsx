import {
  LayoutDashboardIcon,
  NotebookPenIcon,
  SettingsIcon,
} from "lucide-react"

/** Menu groups, shared by the sidebar and the command palette. */
export const NAV_GROUPS = [
  {
    label: "nav.overview",
    items: [
      { title: "nav.dashboard", to: "/", icon: <LayoutDashboardIcon /> },
      { title: "nav.notes", to: "/notes", icon: <NotebookPenIcon /> },
    ],
  },
  {
    label: "nav.system",
    items: [{ title: "nav.settings", to: "/settings", icon: <SettingsIcon /> }],
  },
] as const
