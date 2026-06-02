import { useQuery } from "@tanstack/react-query";
import { Users, MessagesSquare, ArrowDownToLine, ArrowUpFromLine } from "lucide-react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { api } from "@/lib/api";

export function Dashboard() {
  const { data, isLoading, error } = useQuery({
    queryKey: ["stats"],
    queryFn: api.stats,
    refetchInterval: 5_000,
  });

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">概览</h1>
        <p className="text-sm text-muted-foreground">实时数据，每 5 秒自动刷新</p>
      </div>

      {error && (
        <p className="text-sm text-destructive">加载失败：{(error as Error).message}</p>
      )}

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
        <StatCard
          label="公众号"
          value={data?.accounts}
          loading={isLoading}
          icon={<Users className="h-5 w-5" />}
        />
        <StatCard
          label="消息总数"
          value={data?.messages_total}
          loading={isLoading}
          icon={<MessagesSquare className="h-5 w-5" />}
        />
        <StatCard
          label="入站消息"
          value={data?.messages_in}
          loading={isLoading}
          icon={<ArrowDownToLine className="h-5 w-5 text-emerald-600" />}
        />
        <StatCard
          label="出站消息"
          value={data?.messages_out}
          loading={isLoading}
          icon={<ArrowUpFromLine className="h-5 w-5 text-sky-600" />}
        />
      </div>
    </div>
  );
}

function StatCard({
  label,
  value,
  loading,
  icon,
}: {
  label: string;
  value?: number;
  loading: boolean;
  icon: React.ReactNode;
}) {
  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
        <CardTitle className="text-sm font-medium text-muted-foreground">
          {label}
        </CardTitle>
        {icon}
      </CardHeader>
      <CardContent>
        <div className="text-3xl font-bold">
          {loading ? "—" : value ?? 0}
        </div>
      </CardContent>
    </Card>
  );
}
