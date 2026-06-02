import { useEffect, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { useQuery } from "@tanstack/react-query";
import { ArrowDownToLine, ArrowUpFromLine, Filter } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { api } from "@/lib/api";
import { formatDateTime } from "@/lib/utils";

type Direction = "all" | "in" | "out";

export function Messages() {
  const [searchParams, setSearchParams] = useSearchParams();
  const initialAccount = searchParams.get("account_id");
  const [accountId, setAccountId] = useState<number | "all">(
    initialAccount ? Number(initialAccount) : "all"
  );
  const [direction, setDirection] = useState<Direction>("all");
  const [offset, setOffset] = useState(0);
  const limit = 20;

  // Keep URL in sync when filter changes
  useEffect(() => {
    const next = new URLSearchParams(searchParams);
    if (accountId === "all") next.delete("account_id");
    else next.set("account_id", String(accountId));
    setSearchParams(next, { replace: true });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [accountId]);

  const accountsQuery = useQuery({
    queryKey: ["accounts"],
    queryFn: api.accounts.list,
  });

  const messagesQuery = useQuery({
    queryKey: ["messages", accountId, direction, offset],
    queryFn: () =>
      api.messages.list({
        account_id: accountId === "all" ? undefined : accountId,
        direction: direction === "all" ? undefined : direction,
        limit,
        offset,
      }),
    refetchInterval: 5_000,
  });

  const accountName = (id: number) =>
    accountsQuery.data?.find((a) => a.id === id)?.name ?? `#${id}`;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">消息</h1>
        <p className="text-sm text-muted-foreground">
          所有公众号收发的消息，每 5 秒自动刷新
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-3 rounded-lg border bg-card p-3">
        <Filter className="h-4 w-4 text-muted-foreground" />
        <FilterSelect
          label="公众号"
          value={String(accountId)}
          options={[
            { value: "all", label: "全部" },
            ...(accountsQuery.data ?? []).map((a) => ({
              value: String(a.id),
              label: a.name,
            })),
          ]}
          onChange={(v) => {
            setOffset(0);
            setAccountId(v === "all" ? "all" : Number(v));
          }}
        />
        <FilterSelect
          label="方向"
          value={direction}
          options={[
            { value: "all", label: "全部" },
            { value: "in", label: "入站" },
            { value: "out", label: "出站" },
          ]}
          onChange={(v) => {
            setOffset(0);
            setDirection(v as Direction);
          }}
        />
        <span className="ml-auto text-sm text-muted-foreground">
          共 {messagesQuery.data?.total ?? 0} 条
        </span>
      </div>

      <div className="rounded-lg border bg-card">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-16">#</TableHead>
              <TableHead className="w-20">方向</TableHead>
              <TableHead className="w-20">类型</TableHead>
              <TableHead>From</TableHead>
              <TableHead>To</TableHead>
              <TableHead>内容 / 事件</TableHead>
              <TableHead>公众号</TableHead>
              <TableHead>时间</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {messagesQuery.isLoading && (
              <TableRow>
                <TableCell colSpan={8} className="text-center text-muted-foreground">
                  加载中…
                </TableCell>
              </TableRow>
            )}
            {!messagesQuery.isLoading && (messagesQuery.data?.items.length ?? 0) === 0 && (
              <TableRow>
                <TableCell colSpan={8} className="text-center text-muted-foreground">
                  暂无消息
                </TableCell>
              </TableRow>
            )}
            {messagesQuery.data?.items.map((m) => (
              <TableRow key={m.id}>
                <TableCell className="text-muted-foreground">{m.id}</TableCell>
                <TableCell>
                  {m.direction === "in" ? (
                    <Badge variant="secondary" className="bg-emerald-100 text-emerald-800">
                      <ArrowDownToLine className="h-3 w-3 mr-1" />
                      入站
                    </Badge>
                  ) : (
                    <Badge variant="secondary" className="bg-sky-100 text-sky-800">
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
                <TableCell className="text-sm text-muted-foreground">
                  {accountName(m.account_id)}
                </TableCell>
                <TableCell className="text-xs text-muted-foreground">
                  {formatDateTime(m.created_at)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>

      <div className="flex items-center justify-between">
        <div className="text-sm text-muted-foreground">
          {offset + 1} – {Math.min(offset + limit, messagesQuery.data?.total ?? 0)} / {messagesQuery.data?.total ?? 0}
        </div>
        <div className="space-x-2">
          <Button
            variant="outline"
            size="sm"
            disabled={offset === 0}
            onClick={() => setOffset((o) => Math.max(0, o - limit))}
          >
            上一页
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={
              !messagesQuery.data ||
              offset + limit >= messagesQuery.data.total
            }
            onClick={() => setOffset((o) => o + limit)}
          >
            下一页
          </Button>
        </div>
      </div>
    </div>
  );
}

function FilterSelect({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
}) {
  return (
    <label className="inline-flex items-center gap-2 text-sm">
      <span className="text-muted-foreground">{label}:</span>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="h-8 rounded-md border border-input bg-background px-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value}>
            {opt.label}
          </option>
        ))}
      </select>
    </label>
  );
}
