import { createFileRoute } from "@tanstack/react-router"
import { NotesPage } from "@/features/notes/notes-page"

export const Route = createFileRoute("/notes")({
  // `?new=true` opens the create form (used by the command palette).
  validateSearch: (search): { new?: boolean } =>
    search.new === true ? { new: true } : {},
  component: NotesRoute,
})

function NotesRoute() {
  const { new: creating = false } = Route.useSearch()
  const navigate = Route.useNavigate()
  return (
    <NotesPage
      creating={creating}
      onCreatingChange={(open) =>
        void navigate({ search: open ? { new: true } : {}, replace: true })
      }
    />
  )
}
