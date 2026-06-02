import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { Send } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { api, type Account } from "@/lib/api";

type MsgType = "text" | "image";

export function KfTab({ account }: { account: Account }) {
  const [openid, setOpenid] = useState("");
  const [msgType, setMsgType] = useState<MsgType>("text");
  const [content, setContent] = useState("");
  const [mediaId, setMediaId] = useState("");

  const sendMutation = useMutation({
    mutationFn: () => {
      const payload =
        msgType === "text"
          ? { touser: openid, msgtype: "text", text: { content } }
          : { touser: openid, msgtype: "image", image: { media_id: mediaId } };
      return api.accounts.kfSend(account.id, payload);
    },
    onSuccess: () => toast.success("已发送（请前往微信确认到达）"),
    onError: (e: Error) => toast.error(e.message),
  });

  const canSend =
    openid.length > 0 &&
    ((msgType === "text" && content.length > 0) ||
      (msgType === "image" && mediaId.length > 0));

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">客服消息</CardTitle>
        <CardDescription>
          仅可发给 48 小时内有过互动的用户。文本类用于在线咨询，图片需要先有 media_id。
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="space-y-1.5">
          <Label>目标用户 OpenID</Label>
          <Input
            value={openid}
            onChange={(e) => setOpenid(e.target.value)}
            placeholder="o-xxxxxxxxxxxxx"
          />
        </div>
        <div className="space-y-1.5">
          <Label>消息类型</Label>
          <select
            value={msgType}
            onChange={(e) => setMsgType(e.target.value as MsgType)}
            className="h-10 rounded-md border border-input bg-background px-3 text-sm"
          >
            <option value="text">文本 (text)</option>
            <option value="image">图片 (image)</option>
          </select>
        </div>
        {msgType === "text" ? (
          <div className="space-y-1.5">
            <Label>内容</Label>
            <Textarea
              value={content}
              onChange={(e) => setContent(e.target.value)}
              placeholder="要发送的文本"
              className="min-h-[120px]"
            />
          </div>
        ) : (
          <div className="space-y-1.5">
            <Label>media_id</Label>
            <Input
              value={mediaId}
              onChange={(e) => setMediaId(e.target.value)}
              placeholder="可来自素材列表的 media_id"
            />
          </div>
        )}
        <Button
          onClick={() => sendMutation.mutate()}
          disabled={!canSend || sendMutation.isPending}
        >
          <Send className="h-4 w-4" />
          {sendMutation.isPending ? "发送中…" : "发送"}
        </Button>
      </CardContent>
    </Card>
  );
}
