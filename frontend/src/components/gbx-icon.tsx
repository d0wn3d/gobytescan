import { cn } from "@/lib/utils";

export function GbxIcon({ className }: { className?: string }) {
  return (
    <img
      src="/icons/gobyte.png"
      alt="GBX"
      title="GBX"
      className={cn("inline-block h-[0.875em] w-auto align-middle", className)}
    />
  );
}
