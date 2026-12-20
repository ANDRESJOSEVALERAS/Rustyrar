import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-[var(--rr-r-8)] text-[13px] font-medium transition-colors duration-[120ms] disabled:pointer-events-none disabled:opacity-45 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 cursor-pointer",
  {
    variants: {
      variant: {
        default:
          "bg-primary text-primary-foreground hover:bg-[var(--rr-signal-hover)] active:bg-[var(--rr-signal-pressed)]",
        outline:
          "border border-[var(--rr-line-strong)] bg-transparent text-foreground hover:bg-[var(--rr-wash)] active:bg-[var(--rr-wash-strong)]",
        secondary:
          "bg-[var(--rr-wash)] text-foreground hover:bg-[var(--rr-wash-strong)]",
        ghost:
          "bg-transparent text-foreground hover:bg-[var(--rr-wash)] active:bg-[var(--rr-wash-strong)]",
        destructive:
          "bg-[var(--rr-danger)] text-white hover:bg-[var(--rr-danger-hover)]",
      },
      size: {
        default: "h-8 px-3",
        sm: "h-[26px] px-2.5 text-[12px] rounded-[var(--rr-r-8)]",
        xs: "h-6 px-2 text-[12px] rounded-[var(--rr-r-4)]",
        icon: "size-8",
        "icon-sm": "size-[26px]",
        "icon-xs": "size-6 rounded-[var(--rr-r-4)]",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, type = "button", ...props }, ref) => (
    <button
      ref={ref}
      type={type}
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  ),
);
Button.displayName = "Button";

export { buttonVariants };
