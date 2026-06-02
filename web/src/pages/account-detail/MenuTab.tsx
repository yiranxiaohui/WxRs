import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { DownloadCloud, Trash2, UploadCloud, Wand2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Textarea } from "@/components/ui/textarea";
import { api, type Account } from "@/lib/api";

const TEMPLATE = JSON.stringify(
  {
    button: [
      { type: "click", name: "Hello", key: "BTN_HELLO" },
      {
        name: "Menu",
        sub_button: [
          { type: "view", name: "Docs", url: "https://example.com" },
          { type: "click", name: "Ping", key: "BTN_PING" },
        ],
      },
    ],
  },
  null,
  2,
);

export function MenuTab({ account }: { account: Account }) {
  const [draft, setDraft] = useState<string>(TEMPLATE);

  const currentMenu = useQuery({
    queryKey: ["menu", account.id],
    queryFn: () => api.accounts.menuGet(account.id),
    enabled: false,
  });

  const fetchMutation = useMutation({
    mutationFn: () => api.accounts.menuGet(account.id),
    onSuccess: (data) => {
      setDraft(JSON.stringify(data, null, 2));
      toast.success("已拉取当前菜单");
    },
    onError: (e: Error) => toast.error(e.message),
  });

  const publishMutation = useMutation({
    mutationFn: () => {
      let payload: unknown;
      try {
        payload = JSON.parse(draft);
      } catch (e) {
        throw new Error(`JSON 解析失败：${(e as Error).message}`);
      }
      return api.accounts.menuCreate(account.id, payload);
    },
    onSuccess: () => toast.success("菜单已发布到微信"),
    onError: (e: Error) => toast.error(e.message),
  });

  const deleteMutation = useMutation({
    mutationFn: () => api.accounts.menuDelete(account.id),
    onSuccess: () => toast.success("已删除当前菜单"),
    onError: (e: Error) => toast.error(e.message),
  });

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">自定义菜单</CardTitle>
        <CardDescription>
          编辑菜单 JSON 后点击"发布"，会替换公众号底部菜单（微信侧最多缓存 24 小时）
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        <div className="flex flex-wrap gap-2">
          <Button
            size="sm"
            variant="outline"
            onClick={() => fetchMutation.mutate()}
            disabled={fetchMutation.isPending}
          >
            <DownloadCloud className="h-3.5 w-3.5" />
            拉取当前
          </Button>
          <Button
            size="sm"
            variant="outline"
            onClick={() => setDraft(TEMPLATE)}
          >
            <Wand2 className="h-3.5 w-3.5" />
            插入模板
          </Button>
          <Button
            size="sm"
            onClick={() => publishMutation.mutate()}
            disabled={publishMutation.isPending}
          >
            <UploadCloud className="h-3.5 w-3.5" />
            {publishMutation.isPending ? "发布中…" : "发布到微信"}
          </Button>
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              if (confirm("删除当前菜单？")) deleteMutation.mutate();
            }}
            disabled={deleteMutation.isPending}
          >
            <Trash2 className="h-3.5 w-3.5 text-destructive" />
            删除当前
          </Button>
        </div>
        <Textarea
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          spellCheck={false}
          className="min-h-[360px] font-mono text-xs"
        />
        {currentMenu.error && (
          <p className="text-sm text-destructive">
            {(currentMenu.error as Error).message}
          </p>
        )}
      </CardContent>
    </Card>
  );
}
