import { cn } from "@/lib/utils";

export function Badge({ className, children }: { className?: string; children: React.ReactNode }) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-full border border-[var(--border)] bg-[var(--hover)] px-2 py-0.5 text-[11px] text-[var(--muted)]",
        className,
      )}
    >
      {children}
    </span>
  );
}
