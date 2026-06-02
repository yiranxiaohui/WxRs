import { NavLink, Outlet } from "react-router-dom";
import { LayoutDashboard, Users, MessagesSquare } from "lucide-react";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/", label: "概览", icon: LayoutDashboard, end: true },
  { to: "/accounts", label: "公众号", icon: Users },
  { to: "/messages", label: "消息", icon: MessagesSquare },
];

export function Layout() {
  return (
    <div className="flex min-h-screen bg-muted/30">
      <aside className="w-60 shrink-0 border-r bg-background">
        <div className="flex h-14 items-center border-b px-6">
          <span className="text-base font-semibold">wxrs</span>
          <span className="ml-2 text-xs text-muted-foreground">公众号管理</span>
        </div>
        <nav className="space-y-1 p-3">
          {navItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.end}
              className={({ isActive }) =>
                cn(
                  "flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors",
                  isActive
                    ? "bg-secondary text-secondary-foreground"
                    : "text-muted-foreground hover:bg-accent hover:text-accent-foreground"
                )
              }
            >
              <item.icon className="h-4 w-4" />
              {item.label}
            </NavLink>
          ))}
        </nav>
      </aside>
      <main className="flex-1 overflow-x-hidden p-8">
        <Outlet />
      </main>
    </div>
  );
}
