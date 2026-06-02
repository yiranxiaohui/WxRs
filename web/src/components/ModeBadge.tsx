import { Lock, ShieldOff } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

export type Mode = "plain" | "aes";

export function modeOf(encodingAesKey: string | null | undefined): Mode {
  return encodingAesKey ? "aes" : "plain";
}

export function ModeBadge({
  encodingAesKey,
  className,
}: {
  encodingAesKey: string | null | undefined;
  className?: string;
}) {
  const mode = modeOf(encodingAesKey);

  if (mode === "aes") {
    return (
      <Badge
        variant="secondary"
        title="已配置 EncodingAESKey，可处理兼容/安全模式的加密消息"
        className={cn(
          "bg-emerald-100 text-emerald-800 hover:bg-emerald-100",
          className,
        )}
      >
        <Lock className="h-3 w-3 mr-1" />
        加密就绪
      </Badge>
    );
  }

  return (
    <Badge
      variant="outline"
      title="未配置 EncodingAESKey，仅支持明文消息"
      className={cn("text-muted-foreground", className)}
    >
      <ShieldOff className="h-3 w-3 mr-1" />
      明文
    </Badge>
  );
}
