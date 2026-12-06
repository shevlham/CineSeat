import type { ApiErrorBody, ApiSuccess } from '@/types/api';

const BASE_URL: string = import.meta.env.VITE_API_BASE_URL ?? '/api';

/** Error yang dilempar untuk setiap respons non-2xx, membawa kode error dari backend. */
export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details: unknown;

  constructor(status: number, code: string, message: string, details?: unknown) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
    this.details = details;
  }

  /** Pesan per field dari `VALIDATION_ERROR`, mis. `{ email: ['must be ...'] }`. */
  fieldErrors(): Record<string, string[]> {
    if (this.code !== 'VALIDATION_ERROR' || typeof this.details !== 'object' || this.details === null) {
      return {};
    }
    const out: Record<string, string[]> = {};
    for (const [key, value] of Object.entries(this.details)) {
      if (Array.isArray(value)) out[key] = value.map(String);
    }
    return out;
  }
}

type TokenProvider = () => string | null;
let getToken: TokenProvider = () => null;
let onUnauthorized: () => void = () => {};

/** Didaftarkan oleh fitur auth agar setiap request membawa bearer token. */
export function setTokenProvider(provider: TokenProvider): void {
  getToken = provider;
}

/** Dipanggil saat request bertoken ditolak 401 (token kedaluwarsa/tidak valid). */
export function setUnauthorizedHandler(handler: () => void): void {
  onUnauthorized = handler;
}

function isErrorBody(value: unknown): value is ApiErrorBody {
  return (
    typeof value === 'object' &&
    value !== null &&
    'error' in value &&
    typeof (value as ApiErrorBody).error?.code === 'string'
  );
}

export async function parseResponse<T>(res: Response): Promise<ApiSuccess<T>> {
  const text = await res.text();
  let body: unknown = null;
  if (text) {
    try {
      body = JSON.parse(text);
    } catch {
      body = null;
    }
  }

  if (!res.ok) {
    if (isErrorBody(body)) {
      const { code, message, details } = body.error;
      throw new ApiError(res.status, code, message, details);
    }
    throw new ApiError(res.status, 'HTTP_ERROR', `Request failed with status ${res.status}`);
  }

  if (res.status === 204) {
    return { data: undefined as T };
  }
  if (typeof body !== 'object' || body === null || !('data' in body)) {
    throw new ApiError(res.status, 'BAD_RESPONSE', 'Response did not match the API envelope');
  }
  return body as ApiSuccess<T>;
}

export interface RequestOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  body?: unknown;
  headers?: Record<string, string>;
  signal?: AbortSignal;
}

export async function request<T>(path: string, opts: RequestOptions = {}): Promise<ApiSuccess<T>> {
  const headers: Record<string, string> = { Accept: 'application/json', ...opts.headers };
  if (opts.body !== undefined) headers['Content-Type'] = 'application/json';
  const token = getToken();
  if (token) headers.Authorization = `Bearer ${token}`;

  let res: Response;
  try {
    res = await fetch(`${BASE_URL}${path}`, {
      method: opts.method ?? 'GET',
      headers,
      body: opts.body === undefined ? undefined : JSON.stringify(opts.body),
      signal: opts.signal,
    });
  } catch (err) {
    if (err instanceof DOMException && err.name === 'AbortError') throw err;
    throw new ApiError(0, 'NETWORK_ERROR', 'Tidak dapat terhubung ke server.');
  }
  try {
    return await parseResponse<T>(res);
  } catch (err) {
    if (err instanceof ApiError && err.status === 401 && token) onUnauthorized();
    throw err;
  }
}

/** Pintasan untuk endpoint yang hanya perlu `data`. */
export async function get<T>(path: string, signal?: AbortSignal): Promise<T> {
  return (await request<T>(path, { signal })).data;
}

export async function post<T>(path: string, body: unknown): Promise<T> {
  return (await request<T>(path, { method: 'POST', body })).data;
}

/** Membuat query string dari objek, melewati nilai kosong. */
export function qs(params: Record<string, string | number | boolean | null | undefined>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null || value === '') continue;
    search.set(key, String(value));
  }
  const s = search.toString();
  return s ? `?${s}` : '';
}

export async function put<T>(path: string, body: unknown): Promise<T> {
  return (await request<T>(path, { method: 'PUT', body })).data;
}

export async function patch<T>(path: string, body: unknown): Promise<T> {
  return (await request<T>(path, { method: 'PATCH', body })).data;
}

export async function del(path: string): Promise<void> {
  await request<void>(path, { method: 'DELETE' });
}
