import { useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  ArrowLeft,
  Pencil,
  RefreshCw,
  Copy,
  Eye,
  EyeOff,
  CheckCircle2,
  AlertTriangle,
  CircleSlash,
  ArrowDownToLine,
  ArrowUpFromLine,
  Trash2,
} from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Badge } from "@/components/ui/badge";
import { ModeBadge } from "@/components/ModeBadge";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import {
  api,
  type Account,
  type UpdateAccountPayload,
} from "@/lib/api";
import { formatDateTime } from "@/lib/utils";
import { MenuTab } from "./account-detail/MenuTab";
import { MaterialTab } from "./account-detail/MaterialTab";
import { KfTab } from "./account-detail/KfTab";

export function AccountDetail() {
  const params = useParams<{ id: string }>();
  const id = Number(params.id);
  const navigate = useNavigate();
  const qc = useQueryClient();

  const [editOpen, setEditOpen] = useState(false);
  const [showSecret, setShowSecret] = useState(false);
  const [showToken, setShowToken] = useState(false);
  const [showAccess, setShowAccess] = useState(false);

  const accountQuery = useQuery({
    queryKey: ["account", id],
    queryFn: () => api.accounts.get(id),
    enabled: Number.isFinite(id),
  });

  const tokenStatusQuery = useQuery({
    queryKey: ["account", id, "token-status"],
    queryFn: () => api.accounts.tokenStatus(id),
    enabled: Number.isFinite(id),
    refetchInterval: 10_000,
  });

  const messagesQuery = useQuery({
    queryKey: ["messages", id, "recent"],
    queryFn: () => api.messages.list({ account_id: id, limit: 10 }),
    enabled: Number.isFinite(id),
    refetchInterval: 5_000,
  });

  const refreshMutation = useMutation({
    mutationFn: () => api.accounts.refreshToken(id),
    onSuccess: () => {
      toast.success("已强制刷新 access_token");
      qc.invalidateQueries({ queryKey: ["account", id, "token-status"] });
    },
    onError: (e: Error) => toast.error(e.message),
  });

  const fetchMutation = useMutation({
    mutationFn: () => api.accounts.accessToken(id),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["account", id, "token-status"] });
    },
    onError: (e: Error) => toast.error(e.message),
  });

  const removeMutation = useMutation({
    mutationFn: () => api.accounts.remove(id),
    onSuccess: () => {
      toast.success("公众号已删除");
      qc.invalidateQueries({ queryKey: ["accounts"] });
      qc.invalidateQueries({ queryKey: ["stats"] });
      navigate("/accounts");
    },
    onError: (e: Error) => toast.error(e.message),
  });

  if (!Number.isFinite(id)) {
    return <p className="text-sm text-destructive">无效的账号 ID</p>;
  }

  if (accountQuery.isLoading) {
    return <p className="text-sm text-muted-foreground">加载中…</p>;
  }

  if (accountQuery.error) {
    return (
      <div className="space-y-3">
        <p className="text-sm text-destructive">
          加载失败：{(accountQuery.error as Error).message}
        </p>
        <Button variant="outline" size="sm" asChild>
          <Link to="/accounts">
            <ArrowLeft className="h-4 w-4" />
            返回账号列表
          </Link>
        </Button>
      </div>
    );
  }

  const acc = accountQuery.data!;
  const status = tokenStatusQuery.data;

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-2">
        <Button variant="ghost" size="sm" asChild>
          <Link to="/accounts">
            <ArrowLeft className="h-4 w-4" />
            返回
          </Link>
        </Button>
      </div>

      <div className="flex items-start justify-between">
        <div>
          <div className="flex items-center gap-2">
            <h1 className="text-2xl font-semibold tracking-tight">{acc.name}</h1>
            <ModeBadge encodingAesKey={acc.encoding_aes_key} />
          </div>
          <p className="text-sm text-muted-foreground">
            ID #{acc.id} · 创建于 {formatDateTime(acc.created_at)}
          </p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => setEditOpen(true)}>
            <Pencil className="h-4 w-4" />
            编辑
          </Button>
          <Button
            variant="outline"
            onClick={() => {
              if (confirm(`删除公众号 "${acc.name}"？此操作不可撤销。`)) {
                removeMutation.mutate();
              }
            }}
          >
            <Trash2 className="h-4 w-4 text-destructive" />
            删除
          </Button>
        </div>
      </div>

      <Tabs defaultValue="overview">
        <TabsList>
          <TabsTrigger value="overview">概览</TabsTrigger>
          <TabsTrigger value="menu">自定义菜单</TabsTrigger>
          <TabsTrigger value="material">素材</TabsTrigger>
          <TabsTrigger value="kf">客服消息</TabsTrigger>
        </TabsList>

        <TabsContent value="overview" className="mt-6 space-y-6">
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
        <Card className="lg:col-span-2">
          <CardHeader>
            <CardTitle className="text-base">接入信息</CardTitle>
            <CardDescription>微信公众号后台对应的服务器配置</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <Field label="AppID">
              <code className="rounded bg-muted px-2 py-1 text-xs">{acc.app_id}</code>
            </Field>
            <Field label="AppSecret">
              <SecretInline
                value={acc.app_secret}
                visible={showSecret}
                onToggle={() => setShowSecret((v) => !v)}
              />
            </Field>
            <Field label="Token">
              <SecretInline
                value={acc.token}
                visible={showToken}
                onToggle={() => setShowToken((v) => !v)}
              />
            </Field>
            <Field label="EncodingAESKey">
              {acc.encoding_aes_key ? (
                <SecretInline
                  value={acc.encoding_aes_key}
                  visible={showAccess}
                  onToggle={() => setShowAccess((v) => !v)}
                />
              ) : (
                <span className="text-sm text-muted-foreground">未配置（明文模式）</span>
              )}
            </Field>
            <Field label="更新时间">
              <span className="text-sm text-muted-foreground">
                {formatDateTime(acc.updated_at)}
              </span>
            </Field>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle className="text-base">access_token</CardTitle>
            <CardDescription>三级缓存（内存 → DB → 微信）</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <TokenStatusBlock status={status} />
            <div className="flex gap-2">
              <Button
                size="sm"
                variant="outline"
                onClick={() => fetchMutation.mutate()}
                disabled={fetchMutation.isPending}
              >
                {status?.valid ? "查看 token" : "立即获取"}
              </Button>
              <Button
                size="sm"
                variant="outline"
                onClick={() => refreshMutation.mutate()}
                disabled={refreshMutation.isPending}
              >
                <RefreshCw className="h-3.5 w-3.5" />
                {refreshMutation.isPending ? "刷新中…" : "强制刷新"}
              </Button>
            </div>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <div>
            <CardTitle className="text-base">最近消息</CardTitle>
            <CardDescription>该公众号最近 10 条收发记录</CardDescription>
          </div>
          <Button variant="ghost" size="sm" asChild>
            <Link to={`/messages?account_id=${acc.id}`}>查看全部 →</Link>
          </Button>
        </CardHeader>
        <CardContent className="p-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead className="w-20">方向</TableHead>
                <TableHead className="w-20">类型</TableHead>
                <TableHead>From</TableHead>
                <TableHead>To</TableHead>
                <TableHead>内容</TableHead>
                <TableHead>时间</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {messagesQuery.isLoading && (
                <TableRow>
                  <TableCell colSpan={6} className="text-center text-muted-foreground">
                    加载中…
                  </TableCell>
                </TableRow>
              )}
              {!messagesQuery.isLoading &&
                (messagesQuery.data?.items.length ?? 0) === 0 && (
                  <TableRow>
                    <TableCell colSpan={6} className="text-center text-muted-foreground">
                      暂无消息
                    </TableCell>
                  </TableRow>
                )}
              {messagesQuery.data?.items.map((m) => (
                <TableRow key={m.id}>
                  <TableCell>
                    {m.direction === "in" ? (
                      <Badge
                        variant="secondary"
                        className="bg-emerald-100 text-emerald-800"
                      >
                        <ArrowDownToLine className="h-3 w-3 mr-1" />
                        入站
                      </Badge>
                    ) : (
                      <Badge
                        variant="secondary"
                        className="bg-sky-100 text-sky-800"
                      >
                        <ArrowUpFromLine className="h-3 w-3 mr-1" />
                        出站
                      </Badge>
                    )}
                  </TableCell>
                  <TableCell>
                    <Badge variant="outline">{m.msg_type}</Badge>
                  </TableCell>
                  <TableCell className="font-mono text-xs">{m.from_user}</TableCell>
                  <TableCell className="font-mono text-xs">{m.to_user}</TableCell>
                  <TableCell className="max-w-md">
                    {m.event ? (
                      <Badge variant="outline">event: {m.event}</Badge>
                    ) : (
                      <span className="text-sm">{m.content ?? "—"}</span>
                    )}
                  </TableCell>
                  <TableCell className="text-xs text-muted-foreground">
                    {formatDateTime(m.created_at)}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>
        </TabsContent>

        <TabsContent value="menu" className="mt-6">
          <MenuTab account={acc} />
        </TabsContent>
        <TabsContent value="material" className="mt-6">
          <MaterialTab account={acc} />
        </TabsContent>
        <TabsContent value="kf" className="mt-6">
          <KfTab account={acc} />
        </TabsContent>
      </Tabs>

      <EditAccountDialog
        account={acc}
        open={editOpen}
        onOpenChange={setEditOpen}
        onSuccess={() => {
          qc.invalidateQueries({ queryKey: ["account", id] });
          qc.invalidateQueries({ queryKey: ["accounts"] });
        }}
      />
    </div>
  );
}

function Field({
  label,
  children,
}: {
  label: string;
  children: React.ReactNode;
}) {
  return (
    <div className="grid grid-cols-[120px_1fr] items-center gap-3">
      <div className="text-sm text-muted-foreground">{label}</div>
      <div>{children}</div>
    </div>
  );
}

function SecretInline({
  value,
  visible,
  onToggle,
}: {
  value: string;
  visible: boolean;
  onToggle: () => void;
}) {
  return (
    <div className="inline-flex items-center gap-2">
      {visible ? (
        <code className="rounded bg-muted px-2 py-1 text-xs break-all">{value}</code>
      ) : (
        <span className="text-sm text-muted-foreground">••••••••</span>
      )}
      <Button variant="ghost" size="sm" onClick={onToggle}>
        {visible ? (
          <EyeOff className="h-3.5 w-3.5" />
        ) : (
          <Eye className="h-3.5 w-3.5" />
        )}
      </Button>
      {visible && (
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            navigator.clipboard.writeText(value);
            toast.success("已复制");
          }}
        >
          <Copy className="h-3.5 w-3.5" />
        </Button>
      )}
    </div>
  );
}

function TokenStatusBlock({
  status,
}: {
  status: import("@/lib/api").AccessTokenStatus | undefined;
}) {
  if (!status) return <p className="text-sm text-muted-foreground">加载中…</p>;

  if (!status.cached) {
    return (
      <div className="flex items-start gap-2 rounded-md border border-dashed bg-muted/40 p-3">
        <CircleSlash className="h-4 w-4 text-muted-foreground mt-0.5" />
        <div className="text-sm">
          <div className="font-medium">未获取</div>
          <p className="text-muted-foreground text-xs">
            尚未从微信请求过 token。点击"立即获取"以触发首次拉取。
          </p>
        </div>
      </div>
    );
  }

  const seconds = status.seconds_remaining ?? 0;
  const remainingText = formatRemaining(seconds);

  if (!status.valid) {
    return (
      <div className="space-y-2">
        <div className="flex items-start gap-2 rounded-md border bg-amber-50 dark:bg-amber-950/40 border-amber-200 dark:border-amber-900 p-3">
          <AlertTriangle className="h-4 w-4 text-amber-600 mt-0.5" />
          <div className="text-sm">
            <div className="font-medium">已过期</div>
            <p className="text-muted-foreground text-xs">
              下次调用时将自动重新拉取。
            </p>
          </div>
        </div>
        <Meta label="过期时间" value={formatDateTime(status.expires_at)} />
        <Meta label="上次刷新" value={formatDateTime(status.updated_at)} />
      </div>
    );
  }

  const lowRemain = seconds < 600;
  return (
    <div className="space-y-2">
      <div
        className={`flex items-start gap-2 rounded-md border p-3 ${
          lowRemain
            ? "bg-amber-50 dark:bg-amber-950/40 border-amber-200 dark:border-amber-900"
            : "bg-emerald-50 dark:bg-emerald-950/40 border-emerald-200 dark:border-emerald-900"
        }`}
      >
        {lowRemain ? (
          <AlertTriangle className="h-4 w-4 text-amber-600 mt-0.5" />
        ) : (
          <CheckCircle2 className="h-4 w-4 text-emerald-600 mt-0.5" />
        )}
        <div className="text-sm">
          <div className="font-medium">
            {lowRemain ? "即将过期" : "有效"} · 剩余 {remainingText}
          </div>
          <p className="text-muted-foreground text-xs">
            到期前 5 分钟自动刷新
          </p>
        </div>
      </div>
      <Meta label="过期时间" value={formatDateTime(status.expires_at)} />
      <Meta label="上次刷新" value={formatDateTime(status.updated_at)} />
    </div>
  );
}

function Meta({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between text-xs">
      <span className="text-muted-foreground">{label}</span>
      <span className="font-mono">{value}</span>
    </div>
  );
}

function formatRemaining(seconds: number): string {
  if (seconds <= 0) return "0s";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h > 0) return `${h}h ${m}min`;
  if (m > 0) return `${m}min ${s}s`;
  return `${s}s`;
}

function EditAccountDialog({
  account,
  open,
  onOpenChange,
  onSuccess,
}: {
  account: Account;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSuccess: () => void;
}) {
  const [form, setForm] = useState({
    name: account.name,
    app_secret: account.app_secret,
    token: account.token,
    encoding_aes_key: account.encoding_aes_key ?? "",
  });

  // Reset form when account changes (e.g., dialog reopened)
  useResetForm(open, () => {
    setForm({
      name: account.name,
      app_secret: account.app_secret,
      token: account.token,
      encoding_aes_key: account.encoding_aes_key ?? "",
    });
  });

  const mutation = useMutation({
    mutationFn: () => {
      const payload: UpdateAccountPayload = {
        name: form.name,
        app_secret: form.app_secret,
        token: form.token,
        encoding_aes_key: form.encoding_aes_key || null,
      };
      return api.accounts.update(account.id, payload);
    },
    onSuccess: () => {
      toast.success("已更新");
      onOpenChange(false);
      onSuccess();
    },
    onError: (e: Error) => toast.error(e.message),
  });

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>编辑 {account.name}</DialogTitle>
          <DialogDescription>
            AppID 是公众号的唯一标识，不可修改。如需变更请删除后重建。
          </DialogDescription>
        </DialogHeader>
        <form
          className="space-y-4"
          onSubmit={(e) => {
            e.preventDefault();
            mutation.mutate();
          }}
        >
          <FormField
            label="名称"
            value={form.name}
            onChange={(v) => setForm((f) => ({ ...f, name: v }))}
            required
          />
          <FormField
            label="AppSecret"
            value={form.app_secret}
            onChange={(v) => setForm((f) => ({ ...f, app_secret: v }))}
            required
          />
          <FormField
            label="Token"
            value={form.token}
            onChange={(v) => setForm((f) => ({ ...f, token: v }))}
            required
          />
          <FormField
            label="EncodingAESKey（可选）"
            value={form.encoding_aes_key}
            onChange={(v) => setForm((f) => ({ ...f, encoding_aes_key: v }))}
            placeholder="留空表示明文模式"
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
              {mutation.isPending ? "保存中…" : "保存"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function FormField({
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

// Reset form fields when dialog reopens
import { useEffect } from "react";
function useResetForm(open: boolean, reset: () => void) {
  useEffect(() => {
    if (open) reset();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
}
