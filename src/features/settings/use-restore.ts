import { useMutation, useQueryClient } from "@tanstack/react-query"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { commands } from "@/lib/bindings"

/** Restores from a backup the user picks, then reloads everything on screen. */
export function useRestore() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: () => commands.restoreDatabase(),
    onSuccess: (result) => {
      if (!result) return
      toast.success(t("settings.restoreDone"), {
        description:
          result.safetyCopy &&
          t("settings.restoreSafety", { path: result.safetyCopy }),
        duration: 10_000,
      })
    },
    // Also after a failure: the database may have become unavailable.
    onSettled: () => queryClient.invalidateQueries(),
  })
}
