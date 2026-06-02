import { useState } from "react";
import { Link } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Plus, RefreshCw, Trash2, Eye, EyeOff, KeyRound, Copy } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Badge } from "@/components/ui/badge";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { api, type Account, type CreateAccountPayload } from "@/lib/api";
import { formatDateTime } from "@/lib/utils";

export function Accounts() {
  const qc = useQueryClient();
  const [createOpen, setCreateOpen] = useState(false);
  const [tokenDialog, setTokenDialog] = useState<{ id: number; token: string } | null>(
    null
  );
  const [revealed, setRevealed] = useState<Record<number, boolean>>({});

  const { data, isLoading, error } = useQuery({
    queryKey: ["accounts"],
    queryFn: api.accounts.list,
  });

  const removeMutation = useMutation({
    mutationFn: (id: number) => api.accounts.remove(id),
    onSuccess: () => {
      toast.success("已删除");
      qc.invalidateQueries({ queryKey: ["accounts"] });
      qc.invalidateQueries({ queryKey: ["stats"] });
    },
    onError: (e: Error) => toast.error(e.message),
  });

  const tokenMutation = useMutation({
    mutationFn: ({ id, refresh }: { id: number; refresh: boolean }) =>
      refresh ? api.accounts.refreshToken(id) : api.accounts.accessToken(id),
    onSuccess: (res, vars) => {
      setTokenDialog({ id: vars.id, token: res.access_token });
    },
    onError: (e: Error) => toast.error(e.message),
  });

  return (
    <div className="space-y-6">
      <div className="flex items-end justify-between">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">公众号</h1>
          <p className="text-sm text-muted-foreground">
            管理已接入的公众号、查看 access_token
          </p>
        </div>
        <Button onClick={() => setCreateOpen(true)}>
          <Plus className="h-4 w-4" />
          新建公众号
        </Button>
      </div>

      {error && (
        <p className="text-sm text-destructive">加载失败：{(error as Error).message}</p>
      )}

      <div className="rounded-lg border bg-card">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-12">#</TableHead>
              <TableHead>名称</TableHead>
              <TableHead>AppID</TableHead>
              <TableHead>Token</TableHead>
              <TableHead>AES</TableHead>
              <TableHead>创建时间</TableHead>
              <TableHead className="text-right">操作</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {isLoading && (
              <TableRow>
                <TableCell colSpan={7} className="text-center text-muted-foreground">
                  加载中…
                </TableCell>
              </TableRow>
            )}
            {!isLoading && (data?.length ?? 0) === 0 && (
              <TableRow>
                <TableCell colSpan={7} className="text-center text-muted-foreground">
                  还没有公众号，点击右上角"新建公众号"添加一个
                </TableCell>
              </TableRow>
            )}
            {data?.map((acc) => (
              <TableRow key={acc.id}>
                <TableCell className="text-muted-foreground">{acc.id}</TableCell>
                <TableCell className="font-medium">
                  <Link
                    to={`/accounts/${acc.id}`}
                    className="hover:underline underline-offset-4"
                  >
                    {acc.name}
                  </Link>
                </TableCell>
                <TableCell>
                  <code className="rounded bg-muted px-1.5 py-0.5 text-xs">
                    {acc.app_id}
                  </code>
                </TableCell>
                <TableCell>
                  <SecretCell
                    value={acc.token}
                    revealed={!!revealed[acc.id]}
                    onToggle={() =>
                      setRevealed((r) => ({ ...r, [acc.id]: !r[acc.id] }))
                    }
                  />
                </TableCell>
                <TableCell>
                  {acc.encoding_aes_key ? (
                    <Badge variant="secondary">已配置</Badge>
                  ) : (
                    <span className="text-xs text-muted-foreground">未配置</span>
                  )}
                </TableCell>
                <TableCell className="text-muted-foreground text-xs">
                  {formatDateTime(acc.created_at)}
                </TableCell>
                <TableCell className="text-right space-x-1">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => tokenMutation.mutate({ id: acc.id, refresh: false })}
                  >
                    <KeyRound className="h-3.5 w-3.5" />
                    Token
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => tokenMutation.mutate({ id: acc.id, refresh: true })}
                  >
                    <RefreshCw className="h-3.5 w-3.5" />
                    刷新
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                      if (confirm(`删除公众号 "${acc.name}"？此操作不可撤销。`)) {
                        removeMutation.mutate(acc.id);
                      }
                    }}
                  >
                    <Trash2 className="h-3.5 w-3.5 text-destructive" />
                  </Button>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>

      <CreateAccountDialog
        open={createOpen}
        onOpenChange={setCreateOpen}
        onSuccess={() => {
          qc.invalidateQueries({ queryKey: ["accounts"] });
          qc.invalidateQueries({ queryKey: ["stats"] });
        }}
      />

      <Dialog
        open={tokenDialog !== null}
        onOpenChange={(o) => !o && setTokenDialog(null)}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>access_token</DialogTitle>
            <DialogDescription>
              用于主动调用微信 API，自动从缓存或微信刷新。
            </DialogDescription>
          </DialogHeader>
          <div className="rounded-md bg-muted p-3 font-mono text-sm break-all">
            {tokenDialog?.token}
          </div>
          <DialogFooter>
            <Button
              variant="outline"
              onClick={() => {
                if (tokenDialog) {
                  navigator.clipboard.writeText(tokenDialog.token);
                  toast.success("已复制");
                }
              }}
            >
              <Copy className="h-4 w-4" />
              复制
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function SecretCell({
  value,
  revealed,
  onToggle,
}: {
  value: string;
  revealed: boolean;
  onToggle: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onToggle}
      className="inline-flex items-center gap-1.5 rounded hover:bg-accent px-1.5 py-0.5"
      title={revealed ? "点击隐藏" : "点击显示"}
    >
      {revealed ? (
        <>
          <EyeOff className="h-3 w-3" />
          <code className="text-xs">{value}</code>
        </>
      ) : (
        <>
          <Eye className="h-3 w-3" />
          <span className="text-xs text-muted-foreground">••••••</span>
        </>
      )}
    </button>
  );
}

function CreateAccountDialog({
  open,
  onOpenChange,
  onSuccess,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSuccess: (acc: Account) => void;
}) {
  const [form, setForm] = useState<CreateAccountPayload>({
    name: "",
    app_id: "",
    app_secret: "",
    token: "",
    encoding_aes_key: "",
  });

  const mutation = useMutation({
    mutationFn: (payload: CreateAccountPayload) =>
      api.accounts.create({
        ...payload,
        encoding_aes_key: payload.encoding_aes_key || null,
      }),
    onSuccess: (acc) => {
      toast.success(`公众号 "${acc.name}" 已创建`);
      onOpenChange(false);
      onSuccess(acc);
      setForm({ name: "", app_id: "", app_secret: "", token: "", encoding_aes_key: "" });
    },
    onError: (e: Error) => toast.error(e.message),
  });

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>新建公众号</DialogTitle>
          <DialogDescription>填写微信公众号后台的接入信息</DialogDescription>
        </DialogHeader>
        <form
          className="space-y-4"
          onSubmit={(e) => {
            e.preventDefault();
            mutation.mutate(form);
          }}
        >
          <Field
            label="名称"
            value={form.name}
            onChange={(v) => setForm((f) => ({ ...f, name: v }))}
            placeholder="给这个公众号起个备注"
            required
          />
          <Field
            label="AppID"
            value={form.app_id}
            onChange={(v) => setForm((f) => ({ ...f, app_id: v }))}
            placeholder="wx..."
            required
          />
          <Field
            label="AppSecret"
            value={form.app_secret}
            onChange={(v) => setForm((f) => ({ ...f, app_secret: v }))}
            required
          />
          <Field
            label="Token"
            value={form.token}
            onChange={(v) => setForm((f) => ({ ...f, token: v }))}
            placeholder="服务器配置中填写的 Token"
            required
          />
          <Field
            label="EncodingAESKey（可选）"
            value={form.encoding_aes_key ?? ""}
            onChange={(v) => setForm((f) => ({ ...f, encoding_aes_key: v }))}
            placeholder="启用安全模式时填写"
          />
          <DialogFooter>
            <Button
              type="button"
              variant="outline"
              onClick={() => onOpenChange(false)}
            >
              取消
            </Button>
            <Button type="submit" disabled={mutation.isPending}>
              {mutation.isPending ? "创建中…" : "创建"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Field({
  label,
  value,
  onChange,
  placeholder,
  required,
}: {
  label: string;
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  required?: boolean;
}) {
  return (
    <div className="space-y-1.5">
      <Label>{label}</Label>
      <Input
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        required={required}
      />
    </div>
  );
}
