import { cn } from "cn"

/** Strokes use --primary, so the mark follows a rebrand of the palette. */
export function AppLogo({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 32 32"
      aria-hidden="true"
      className={cn("size-7 shrink-0", className)}
    >
      <path
        d="M9 25V12.5a4.5 4.5 0 0 1 8.2-2.6L19.5 13.6"
        fill="none"
        stroke="var(--primary)"
        strokeWidth="3.6"
        strokeLinecap="round"
      />
      <path
        d="M13.5 18.4l2.3 3.7a4.5 4.5 0 0 0 8.2-2.6V7"
        fill="none"
        stroke="var(--primary)"
        strokeOpacity="0.5"
        strokeWidth="3.6"
        strokeLinecap="round"
      />
    </svg>
  )
}
