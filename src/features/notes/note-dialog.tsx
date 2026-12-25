import { useState, type FormEvent } from "react"
import { useMutation, useQueryClient } from "@tanstack/react-query"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Textarea } from "@/components/ui/textarea"
import { CATEGORIES, notesKey } from "@/features/notes/queries"
import { validateNote, type NoteErrors } from "@/features/notes/validate"
import {
  commands,
  NOTE_LIMITS,
  type Note,
  type NoteCategory,
  type NoteInput,
} from "@/lib/bindings"
import { isCommandError } from "@/lib/errors"

/** Create form, or edit form when `note` is given. Mount it to open it. */
export function NoteDialog({
  note,
  onClose,
}: {
  note?: Note
  onClose: () => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [errors, setErrors] = useState<NoteErrors>({})
  const save = useMutation({
    mutationFn: (input: NoteInput) =>
      note ? commands.updateNote(note.id, input) : commands.createNote(input),
    onSuccess: async () => {
      toast.success(t(note ? "notes.updated" : "notes.created"))
      onClose()
      await queryClient.invalidateQueries({ queryKey: notesKey })
    },
    onError: (e) => {
      if (isCommandError(e))
        setErrors(Object.fromEntries(e.fields.map((f) => [f.field, f.rule])))
    },
  })

  function onSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const form = new FormData(e.currentTarget)
    const input: NoteInput = {
      title: String(form.get("title")),
      content: String(form.get("content")),
      category: form.get("category") as NoteCategory,
      isPinned: form.get("isPinned") === "on",
    }
    const found = validateNote(input)
    setErrors(found)
    if (Object.keys(found).length === 0) save.mutate(input)
  }

  const errorProps = (field: keyof NoteErrors) =>
    errors[field]
      ? { "aria-invalid": true, "aria-describedby": `${field}-error` }
      : {}
  const errorMessage = (field: keyof NoteErrors) =>
    errors[field] && (
      <p
        id={`${field}-error`}
        role="alert"
        className="text-xs text-destructive"
      >
        {t(`validation.${errors[field]}`, { max: NOTE_LIMITS[field] })}
      </p>
    )

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !save.isPending) onClose()
      }}
    >
      <DialogContent className="sm:max-w-xl" aria-describedby={undefined}>
        <DialogHeader>
          <DialogTitle>{t(note ? "notes.editTitle" : "notes.new")}</DialogTitle>
        </DialogHeader>
        <form
          id="note-form"
          noValidate
          onSubmit={onSubmit}
          className="grid gap-4"
        >
          <div className="grid gap-2">
            <Label htmlFor="title">{t("notes.field.title")}</Label>
            <Input
              id="title"
              name="title"
              defaultValue={note?.title}
              autoComplete="off"
              required
              {...errorProps("title")}
            />
            {errorMessage("title")}
          </div>
          <div className="grid gap-2">
            <Label htmlFor="content">{t("notes.field.content")}</Label>
            <Textarea
              id="content"
              name="content"
              defaultValue={note?.content}
              rows={8}
              className="max-h-[40svh]"
              {...errorProps("content")}
            />
            {errorMessage("content")}
          </div>
          <div className="flex flex-wrap items-end gap-6">
            <div className="grid gap-2">
              <Label htmlFor="category">{t("notes.field.category")}</Label>
              <Select
                name="category"
                defaultValue={note?.category ?? "personal"}
              >
                <SelectTrigger id="category" className="w-44">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {CATEGORIES.map((c) => (
                    <SelectItem key={c} value={c}>
                      {t(`notes.category.${c}`)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <label className="flex h-9 items-center gap-2 text-sm">
              <Checkbox name="isPinned" defaultChecked={note?.isPinned} />
              {t("notes.field.pinned")}
            </label>
          </div>
        </form>
        <DialogFooter>
          <Button variant="outline" disabled={save.isPending} onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" form="note-form" disabled={save.isPending}>
            {t(save.isPending ? "common.saving" : "common.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
