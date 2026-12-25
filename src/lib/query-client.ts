import { MutationCache, QueryClient } from "@tanstack/react-query"
import { toast } from "sonner"
import { errorText, isCommandError } from "@/lib/errors"

export function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      // Everything is local: no retries, no refetch on focus, and it also
      // works while the computer is offline.
      queries: {
        retry: false,
        staleTime: Infinity,
        refetchOnWindowFocus: false,
        networkMode: "always",
      },
      mutations: { networkMode: "always" },
    },
    mutationCache: new MutationCache({
      onError: (error) => {
        // Forms show field errors next to the field.
        if (isCommandError(error) && error.fields.length > 0) return
        toast.error(errorText(error))
      },
    }),
  })
}

export const queryClient = createQueryClient()
