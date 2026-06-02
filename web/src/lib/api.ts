export interface Account {
  id: number;
  name: string;
  app_id: string;
  app_secret: string;
  token: string;
  encoding_aes_key: string | null;
  created_at: string;
  updated_at: string;
}

export interface Message {
  id: number;
  account_id: number;
  direction: "in" | "out";
  msg_type: string;
  from_user: string;
  to_user: string;
  msg_id: number | null;
  content: string | null;
  event: string | null;
  event_key: string | null;
  media_id: string | null;
  raw: string;
  created_at: string;
}

export interface Stats {
  accounts: number;
  messages_total: number;
  messages_in: number;
  messages_out: number;
}

export interface CreateAccountPayload {
  name: string;
  app_id: string;
  app_secret: string;
  token: string;
  encoding_aes_key?: string | null;
}

export interface UpdateAccountPayload {
  name?: string;
  app_secret?: string;
  token?: string;
  encoding_aes_key?: string | null;
}

export interface AccessTokenStatus {
  cached: boolean;
  access_token: string | null;
  expires_at: string | null;
  updated_at: string | null;
  seconds_remaining: number | null;
  valid: boolean;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    headers: { "content-type": "application/json", ...(init?.headers || {}) },
    ...init,
  });
  if (!res.ok) {
    let detail = "";
    try {
      const body = await res.json();
      detail = body?.error ?? JSON.stringify(body);
    } catch {
      detail = await res.text();
    }
    throw new Error(`${res.status} ${res.statusText}${detail ? `: ${detail}` : ""}`);
  }
  if (res.status === 204) return undefined as T;
  return res.json() as Promise<T>;
}

export const api = {
  stats: () => request<Stats>("/api/stats"),

  accounts: {
    list: () => request<Account[]>("/api/accounts"),
    get: (id: number) => request<Account>(`/api/accounts/${id}`),
    create: (payload: CreateAccountPayload) =>
      request<Account>("/api/accounts", {
        method: "POST",
        body: JSON.stringify(payload),
      }),
    update: (id: number, payload: UpdateAccountPayload) =>
      request<Account>(`/api/accounts/${id}`, {
        method: "PUT",
        body: JSON.stringify(payload),
      }),
    remove: (id: number) =>
      request<void>(`/api/accounts/${id}`, { method: "DELETE" }),
    accessToken: (id: number) =>
      request<{ access_token: string }>(`/api/accounts/${id}/access_token`),
    refreshToken: (id: number) =>
      request<{ access_token: string }>(
        `/api/accounts/${id}/access_token/refresh`,
        { method: "POST" }
      ),
    tokenStatus: (id: number) =>
      request<AccessTokenStatus>(`/api/accounts/${id}/access_token/status`),

    menuGet: (id: number) => request<unknown>(`/api/accounts/${id}/menu`),
    menuCreate: (id: number, menu: unknown) =>
      request<unknown>(`/api/accounts/${id}/menu`, {
        method: "PUT",
        body: JSON.stringify(menu),
      }),
    menuDelete: (id: number) =>
      request<unknown>(`/api/accounts/${id}/menu`, { method: "DELETE" }),

    materialCount: (id: number) =>
      request<unknown>(`/api/accounts/${id}/material/count`),
    materialList: (
      id: number,
      params: { type?: "image" | "video" | "voice" | "news"; offset?: number; count?: number },
    ) => {
      const q = new URLSearchParams();
      Object.entries(params).forEach(([k, v]) => {
        if (v !== undefined && v !== null) q.set(k, String(v));
      });
      const qs = q.toString();
      return request<unknown>(
        `/api/accounts/${id}/material${qs ? `?${qs}` : ""}`,
      );
    },

    kfSend: (id: number, payload: unknown) =>
      request<unknown>(`/api/accounts/${id}/kf/send`, {
        method: "POST",
        body: JSON.stringify(payload),
      }),
  },

  messages: {
    list: (params: {
      account_id?: number;
      direction?: "in" | "out";
      limit?: number;
      offset?: number;
    }) => {
      const q = new URLSearchParams();
      Object.entries(params).forEach(([k, v]) => {
        if (v !== undefined && v !== null) q.set(k, String(v));
      });
      const qs = q.toString();
      return request<{ total: number; items: Message[] }>(
        `/api/messages${qs ? `?${qs}` : ""}`
      );
    },
  },
};
