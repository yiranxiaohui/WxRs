import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { RefreshCw } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { api, type Account } from "@/lib/api";
import { formatDateTime } from "@/lib/utils";

type Kind = "image" | "video" | "voice" | "news";

interface MaterialCount {
  voice_count?: number;
  video_count?: number;
  image_count?: number;
  news_count?: number;
}

interface MaterialItem {
  media_id: string;
  name?: string;
  update_time?: number;
  url?: string;
  tags?: string[];
}

interface MaterialList {
  total_count?: number;
  item_count?: number;
  item: MaterialItem[];
}

export function MaterialTab({ account }: { account: Account }) {
  const [kind, setKind] = useState<Kind>("image");
  const [offset, setOffset] = useState(0);
  const pageSize = 20;

  const countQuery = useQuery({
    queryKey: ["material", account.id, "count"],
    queryFn: () =>
      api.accounts.materialCount(account.id) as Promise<MaterialCount>,
  });

  const listQuery = useQuery({
    queryKey: ["material", account.id, "list", kind, offset],
    queryFn: () =>
      api.accounts.materialList(account.id, {
        type: kind,
        offset,
        count: pageSize,
      }) as Promise<MaterialList>,
  });

  const total = listQuery.data?.total_count ?? 0;

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle className="text-base">永久素材统计</CardTitle>
          <CardDescription>来自微信 /material/get_materialcount</CardDescription>
        </CardHeader>
        <CardContent className="grid grid-cols-2 gap-3 md:grid-cols-4">
          <CountCell label="图片" value={countQuery.data?.image_count} />
          <CountCell label="语音" value={countQuery.data?.voice_count} />
          <CountCell label="视频" value={countQuery.data?.video_count} />
          <CountCell label="图文" value={countQuery.data?.news_count} />
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <div>
            <CardTitle className="text-base">素材列表</CardTitle>
            <CardDescription>
              当前 {kind} · 共 {total} · 显示 {offset + 1} – {Math.min(offset + pageSize, total)}
            </CardDescription>
          </div>
          <div className="flex items-center gap-2">
            <select
              value={kind}
              onChange={(e) => {
                setOffset(0);
                setKind(e.target.value as Kind);
              }}
              className="h-9 rounded-md border border-input bg-background px-2 text-sm"
            >
              <option value="image">图片</option>
              <option value="voice">语音</option>
              <option value="video">视频</option>
              <option value="news">图文</option>
            </select>
            <Button
              size="sm"
              variant="outline"
              onClick={() => listQuery.refetch()}
            >
              <RefreshCw className="h-3.5 w-3.5" />
              刷新
            </Button>
          </div>
        </CardHeader>
        <CardContent className="p-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Media ID</TableHead>
                <TableHead>名称</TableHead>
                <TableHead>URL</TableHead>
                <TableHead>更新时间</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {listQuery.isLoading && (
                <TableRow>
                  <TableCell colSpan={4} className="text-center text-muted-foreground">
                    加载中…
                  </TableCell>
                </TableRow>
              )}
              {listQuery.error && (
                <TableRow>
                  <TableCell colSpan={4} className="text-center text-destructive">
                    {(listQuery.error as Error).message}
                  </TableCell>
                </TableRow>
              )}
              {!listQuery.isLoading &&
                !listQuery.error &&
                (listQuery.data?.item?.length ?? 0) === 0 && (
                  <TableRow>
                    <TableCell colSpan={4} className="text-center text-muted-foreground">
                      暂无素材
                    </TableCell>
                  </TableRow>
                )}
              {listQuery.data?.item?.map((m) => (
                <TableRow key={m.media_id}>
                  <TableCell className="font-mono text-xs break-all">
                    {m.media_id}
                  </TableCell>
                  <TableCell>{m.name ?? "—"}</TableCell>
                  <TableCell className="max-w-xs truncate">
                    {m.url ? (
                      <a
                        href={m.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="text-primary hover:underline text-xs"
                      >
                        {m.url}
                      </a>
                    ) : (
                      "—"
                    )}
                  </TableCell>
                  <TableCell className="text-xs text-muted-foreground">
                    {m.update_time
                      ? formatDateTime(
                          new Date(m.update_time * 1000).toISOString(),
                        )
                      : "—"}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
        <div className="flex items-center justify-end gap-2 p-3">
          <Button
            size="sm"
            variant="outline"
            disabled={offset === 0}
            onClick={() => setOffset((o) => Math.max(0, o - pageSize))}
          >
            上一页
          </Button>
          <Button
            size="sm"
            variant="outline"
            disabled={offset + pageSize >= total}
            onClick={() => setOffset((o) => o + pageSize)}
          >
            下一页
          </Button>
        </div>
      </Card>
    </div>
  );
}

function CountCell({ label, value }: { label: string; value?: number }) {
  return (
    <div className="rounded-md border bg-muted/30 p-3">
      <div className="text-xs text-muted-foreground">{label}</div>
      <div className="text-2xl font-semibold">{value ?? "—"}</div>
    </div>
  );
}
