import { getMnStatusLabel, getMnTypeLabel, getTxTypeLabel, txTypeNum } from "@/lib/format";
import { Badge } from "@/themes/neo/components/ui/badge";

type BadgeVariant =
  | "default"
  | "secondary"
  | "destructive"
  | "outline"
  | "success"
  | "accent"
  | "soft"
  | "soft-accent"
  | "soft-success"
  | "soft-destructive";

const TX_TYPE_VARIANTS: Record<number, BadgeVariant> = {
  0: "soft-accent",
  1: "soft",
  2: "soft",
  3: "soft",
  4: "soft-destructive",
  5: "soft",
  6: "soft",
};

const TX_TYPE_CLASSES: Record<number, string> = {
  0: "bg-blue-500/10 text-blue-600 border-blue-500/20 dark:bg-blue-400/10 dark:text-blue-300",
  1: "bg-violet-500/10 text-violet-600 border-violet-500/20 dark:bg-violet-400/10 dark:text-violet-300",
  2: "bg-indigo-500/10 text-indigo-600 border-indigo-500/20 dark:bg-indigo-400/10 dark:text-indigo-300",
  3: "bg-cyan-500/10 text-cyan-700 border-cyan-500/20 dark:bg-cyan-400/10 dark:text-cyan-300",
  4: "bg-red-500/10 text-red-600 border-red-500/20 dark:bg-red-400/10 dark:text-red-300",
  5: "bg-amber-500/10 text-amber-700 border-amber-500/30 dark:bg-amber-400/10 dark:text-amber-300",
  6: "bg-teal-500/10 text-teal-700 border-teal-500/20 dark:bg-teal-400/10 dark:text-teal-300",
};

export function getMnStatusVariant(status: string): BadgeVariant {
  const s = status.toUpperCase();
  if (s === "ENABLED") return "soft-success";
  if (s.includes("BANNED")) return "soft-destructive";
  return "soft";
}

export function getMnTypeVariant(_type: string): BadgeVariant {
  return "soft";
}

export function getTxTypeVariant(type: number): BadgeVariant {
  return TX_TYPE_VARIANTS[type] ?? "soft";
}

interface TxTypeBadgeProps {
  type: string | number | null | undefined;
}

export function TxTypeBadge({ type }: TxTypeBadgeProps) {
  const n = txTypeNum(type);
  const cls = TX_TYPE_CLASSES[n];
  if (cls) {
    return (
      <Badge variant="outline" className={cls}>
        {getTxTypeLabel(n)}
      </Badge>
    );
  }
  return <Badge variant={getTxTypeVariant(n)}>{getTxTypeLabel(n)}</Badge>;
}

interface MnStatusBadgeProps {
  status: string;
}

export function MnStatusBadge({ status }: MnStatusBadgeProps) {
  return (
    <Badge variant={getMnStatusVariant(status)}>
      {getMnStatusLabel(status)}
    </Badge>
  );
}

interface MnTypeBadgeProps {
  type: string;
}

export function MnTypeBadge({ type }: MnTypeBadgeProps) {
  return <Badge variant={getMnTypeVariant(type)}>{getMnTypeLabel(type)}</Badge>;
}

interface InstantLockBadgeProps {
  locked: boolean | string | null | undefined;
}

export function InstantLockBadge({ locked }: InstantLockBadgeProps) {
  const isLocked =
    typeof locked === "string" ? locked.length > 0 : Boolean(locked);
  return isLocked ? (
    <Badge variant="soft-success">InstantSend</Badge>
  ) : (
    <Badge variant="soft">Pending</Badge>
  );
}

interface ChainLockBadgeProps {
  locked: boolean | null | undefined;
}

export function ChainLockBadge({ locked }: ChainLockBadgeProps) {
  return locked ? <Badge variant="soft-accent">Chain Locked</Badge> : null;
}

interface ConfirmationsBadgeProps {
  confirmations: number;
}

export function ConfirmationsBadge({ confirmations }: ConfirmationsBadgeProps) {
  if (confirmations === 0) return <Badge variant="soft">Unconfirmed</Badge>;
  return (
    <Badge variant="soft-success">
      {confirmations.toLocaleString()}{" "}
      {confirmations === 1 ? "confirm" : "confirms"}
    </Badge>
  );
}
