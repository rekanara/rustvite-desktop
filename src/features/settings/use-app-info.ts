import { useQuery } from "@tanstack/react-query"
import { commands } from "@/lib/bindings"

export function useAppInfo() {
  return useQuery({ queryKey: ["app-info"], queryFn: () => commands.appInfo() })
}
