import * as React from "react";
import * as ProgressPrimitive from "@radix-ui/react-progress";
import * as SeparatorPrimitive from "@radix-ui/react-separator";
import * as SwitchPrimitive from "@radix-ui/react-switch";
import * as TooltipPrimitive from "@radix-ui/react-tooltip";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

export const Input = React.forwardRef<
  HTMLInputElement,
  React.InputHTMLAttributes<HTMLInputElement>
>(({ className, type, ...props }, ref) => (
  <input
    ref={ref}
    type={type}
    className={cn(
      "flex h-8 w-full rounded-[var(--rr-r-8)] border border-[var(--rr-line)] bg-[var(--rr-field-bg)] px-2.5 text-[13px] text-foreground placeholder:text-[var(--rr-text-subtle)] transition-colors duration-[120ms] focus:border-[var(--rr-signal-line)] focus:bg-[var(--rr-field-bg-focus)] focus:outline-none disabled:cursor-not-allowed disabled:opacity-50",
      className,
    )}
    {...props}
  />
));
Input.displayName = "Input";

const badgeVariants = cva(
  "inline-flex items-center gap-1 rounded-[var(--rr-r-4)] px-1.5 py-0.5 text-[11px] font-medium leading-none tabular-nums",
  {
    variants: {
      variant: {
        default: "bg-[var(--rr-signal-wash)] text-[var(--rr-signal)]",
        secondary: "bg-[var(--rr-wash-strong)] text-[var(--rr-text-muted)]",
        outline: "border border-[var(--rr-line)] text-[var(--rr-text-muted)]",
        destructive: "bg-[var(--rr-danger-surface)] text-[var(--rr-danger)]",
        success: "bg-[var(--rr-wash)] text-[var(--rr-synced)]",
      },
    },
    defaultVariants: {
      variant: "secondary",
    },
  },
);

export function Badge({
  className,
  variant,
  ...props
}: React.HTMLAttributes<HTMLSpanElement> & VariantProps<typeof badgeVariants>) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}

export function Keycap({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <kbd
      className={cn(
        "inline-flex items-center justify-center rounded-[var(--rr-r-4)] bg-[var(--rr-keycap-bg)] px-1.5 py-0.5 font-mono text-[11px] leading-none text-[var(--rr-text-muted)]",
        className,
      )}
    >
      {children}
    </kbd>
  );
}

export function Separator({
  className,
  orientation = "horizontal",
  ...props
}: React.ComponentPropsWithoutRef<typeof SeparatorPrimitive.Root>) {
  return (
    <SeparatorPrimitive.Root
      decorative
      orientation={orientation}
      className={cn(
        "shrink-0 bg-[var(--rr-line)]",
        orientation === "horizontal" ? "h-px w-full" : "h-full w-px",
        className,
      )}
      {...props}
    />
  );
}

export function Progress({
  className,
  value = 0,
  ...props
}: React.ComponentPropsWithoutRef<typeof ProgressPrimitive.Root>) {
  const clamped = Math.max(0, Math.min(100, value ?? 0));
  return (
    <ProgressPrimitive.Root
      className={cn(
        "relative h-1.5 w-full overflow-hidden rounded-full bg-[var(--rr-wash-strong)]",
        className,
      )}
      value={clamped}
      {...props}
    >
      <ProgressPrimitive.Indicator
        className="h-full w-full flex-1 bg-primary transition-transform duration-[120ms] ease-out"
        style={{ transform: `translateX(-${100 - clamped}%)` }}
      />
    </ProgressPrimitive.Root>
  );
}

export const Switch = React.forwardRef<
  React.ElementRef<typeof SwitchPrimitive.Root>,
  React.ComponentPropsWithoutRef<typeof SwitchPrimitive.Root>
>(({ className, ...props }, ref) => (
  <SwitchPrimitive.Root
    ref={ref}
    className={cn(
      "peer inline-flex h-5 w-10 shrink-0 cursor-pointer items-center rounded-full border border-transparent transition-colors duration-[120ms] data-[state=checked]:bg-primary data-[state=unchecked]:border-[var(--rr-line-strong)] data-[state=unchecked]:bg-[var(--rr-wash-strong)] disabled:cursor-not-allowed disabled:opacity-45",
      className,
    )}
    {...props}
  >
    <SwitchPrimitive.Thumb className="pointer-events-none block size-3.5 rounded-full bg-[var(--rr-overlay)] shadow-sm transition-transform duration-[120ms] data-[state=checked]:translate-x-[22px] data-[state=unchecked]:translate-x-[2px]" />
  </SwitchPrimitive.Root>
));
Switch.displayName = "Switch";

export function FieldGroup({
  className,
  ...props
}: React.HTMLAttributes<HTMLDivElement>) {
  return <div className={cn("flex flex-col gap-3", className)} {...props} />;
}

export function Field({
  className,
  orientation = "vertical",
  ...props
}: React.HTMLAttributes<HTMLDivElement> & { orientation?: "vertical" | "horizontal" }) {
  return (
    <div
      className={cn(
        orientation === "horizontal"
          ? "flex items-center justify-between gap-4"
          : "flex flex-col gap-1.5",
        className,
      )}
      {...props}
    />
  );
}

export function FieldLabel({
  className,
  ...props
}: React.LabelHTMLAttributes<HTMLLabelElement>) {
  return (
    <label
      className={cn("text-[13px] font-medium text-foreground", className)}
      {...props}
    />
  );
}

export function FieldDescription({
  className,
  ...props
}: React.HTMLAttributes<HTMLParagraphElement>) {
  return (
    <p className={cn("text-[12px] text-[var(--rr-text-subtle)]", className)} {...props} />
  );
}

export function Alert({
  variant = "default",
  className,
  children,
}: {
  variant?: "default" | "destructive";
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <div
      role="alert"
      className={cn(
        "flex items-start gap-2.5 rounded-[var(--rr-r-8)] border px-3 py-2 text-[12px]",
        variant === "destructive"
          ? "border-transparent bg-[var(--rr-danger-surface)] text-foreground [&_svg]:text-[var(--rr-danger)]"
          : "border-[var(--rr-line)] bg-[var(--rr-wash)] text-foreground",
        className,
      )}
    >
      {children}
    </div>
  );
}

export function Empty({
  icon,
  title,
  description,
  actions,
  className,
}: {
  icon: React.ReactNode;
  title: string;
  description: string;
  actions?: React.ReactNode;
  className?: string;
}) {
  return (
    <div
      className={cn(
        "flex flex-1 flex-col items-center justify-center gap-3 px-6 py-10 text-center",
        className,
      )}
    >
      <div className="text-[var(--rr-text-subtle)] [&_svg]:size-8">{icon}</div>
      <div className="flex flex-col gap-1">
        <h2 className="text-[15px] font-semibold text-[var(--rr-text-muted)]">{title}</h2>
        <p className="max-w-md text-[12px] text-[var(--rr-text-subtle)]">{description}</p>
      </div>
      {actions ? <div className="flex flex-wrap items-center justify-center gap-2 pt-1">{actions}</div> : null}
    </div>
  );
}

export const TooltipProvider = TooltipPrimitive.Provider;

export function SimpleTooltip({
  content,
  children,
  side = "bottom",
}: {
  content: string;
  children: React.ReactNode;
  side?: "top" | "bottom" | "left" | "right";
}) {
  return (
    <TooltipPrimitive.Root delayDuration={450}>
      <TooltipPrimitive.Trigger asChild>{children}</TooltipPrimitive.Trigger>
      <TooltipPrimitive.Portal>
        <TooltipPrimitive.Content
          side={side}
          sideOffset={6}
          className="rounded-[var(--rr-r-8)] bg-[var(--rr-overlay)] px-2 py-1 text-[12px] text-foreground shadow-[var(--rr-elev-menu)]"
        >
          {content}
        </TooltipPrimitive.Content>
      </TooltipPrimitive.Portal>
    </TooltipPrimitive.Root>
  );
}
