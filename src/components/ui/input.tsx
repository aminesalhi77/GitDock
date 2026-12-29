import * as React from "react";
import { cn } from "@/lib/utils";

export const Input = React.forwardRef<HTMLInputElement, React.InputHTMLAttributes<HTMLInputElement>>(
  ({ className, ...props }, ref) => (
    <input
      ref={ref}
      className={cn(
        "flex h-9 w-full rounded-gd border border-[var(--border)] bg-[var(--card)] px-3 text-sm text-[var(--text)] outline-none placeholder:text-[var(--muted)]",
        className,
      )}
      {...props}
    />
  ),
);
Input.displayName = "Input";
