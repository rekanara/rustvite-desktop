import { useState } from "react"
import { Channel } from "@tauri-apps/api/core"
import { useMutation, useQuery } from "@tanstack/react-query"
import { commands, type UpdateProgress } from "@/lib/bindings"

/** Checks once per launch; `refetch` checks again. */
export function useUpdateCheck(enabled: boolean) {
  return useQuery({
    queryKey: ["update"],
    queryFn: () => commands.checkForUpdate(),
    enabled,
  })
}

/** Downloads, verifies and installs. The app restarts on success. */
export function useInstallUpdate() {
  const [percent, setPercent] = useState<number | null>(null)
  const install = useMutation({
    mutationFn: () => {
      const progress = new Channel<UpdateProgress>()
      progress.onmessage = (p) => setPercent(p.percent ?? null)
      return commands.installUpdate(progress)
    },
  })
  return { install, percent }
}
