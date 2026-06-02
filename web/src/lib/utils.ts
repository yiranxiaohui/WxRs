import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatDateTime(value: string | null | undefined): string {
  if (!value) return "";
  const d = new Date(value.includes("Z") ? value : value + "Z");
  if (Number.isNaN(d.getTime())) return value;
  return d.toLocaleString();
}
