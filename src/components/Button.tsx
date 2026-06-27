import type { ButtonHTMLAttributes, ReactNode } from "react";

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  children: ReactNode;
  variant?: "primary" | "secondary" | "ghost";
};

export function Button({ children, variant = "primary", ...props }: ButtonProps) {
  return (
    <button className={`button ${variant}`} {...props}>
      {children}
    </button>
  );
}
