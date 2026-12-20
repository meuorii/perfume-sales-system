import { z } from 'zod';
import { useEffect, useState } from 'react';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { ApiFailure } from '../auth/api';
import { queryClient, sessionKey, useSession } from '../auth/queries';

const decimal = z.string();
export const productSchema = z.object({
  id: z.string(), name: z.string(), volumeMl: z.number(), sellingPrice: decimal,
  averageCost: decimal.nullable(), stock: z.number(), reserved: z.number(),
  imageKey: z.string().nullable(), archivedAt: z.string().nullable(), version: z.number(),
  createdAt: z.string(), updatedAt: z.string(),
});
export type Product = z.infer<typeof productSchema>;
export const pageSchema = <T extends z.ZodType>(item: T) => z.object({ items: z.array(item), total: z.number() });
export const movementSchema = z.object({
  id: z.string(), productId: z.string(), productName: z.string(), kind: z.string(), quantity: z.number(),
  previousStock: z.number(), newStock: z.number(), unitCost: decimal, value: decimal, reason: z.string(),
  notes: z.string().nullable(), valuation: z.string(), createdAt: z.string(),
});
export type Movement = z.infer<typeof movementSchema>;
export const summarySchema = z.object({ activeProducts: z.number(), availableStock: z.number(), outOfStock: z.number(), inventoryValue: decimal });
export const saleSchema = z.object({
  id: z.string(), reference: z.string(), receiptReference: z.string().nullable(), status: z.enum(['pending','completed','cancelled','voided']),
  subtotal: decimal, discount: decimal, total: decimal, paymentMethod: z.enum(['cash','gcash','bank']),
  amountReceived: decimal.nullable(), changeAmount: decimal.nullable(), paymentReference: z.string().nullable(),
  createdAt: z.string(), completedAt: z.string().nullable(), cancelledAt: z.string().nullable(), voidedAt: z.string().nullable(),
  voidReason: z.string().nullable(), version: z.number(),
});
export type Sale = z.infer<typeof saleSchema>;
export const detailSchema = z.object({
  sale: saleSchema,
  items: z.array(z.object({ productId: z.string(), productName: z.string(), volumeMl: z.number(), quantity: z.number(), unitPrice: decimal, unitCost: decimal, subtotal: decimal })),
  events: z.array(z.object({ status: z.string(), reason: z.string().nullable(), createdAt: z.string() })),
});
export type SaleDetail = z.infer<typeof detailSchema>;
export const salePageSchema = pageSchema(saleSchema).extend({ completedCount: z.number(), completedTotal: decimal, pendingCount: z.number() });

export async function request<T>(path: string, schema: z.ZodType<T>, options: RequestInit = {}): Promise<T> {
  let response: Response;
  try { response = await fetch('/api/v1' + path, { ...options, credentials: 'same-origin' }); }
  catch { throw new ApiFailure(0, 'NETWORK_ERROR', 'Unable to reach HSI. Check your connection before retrying.'); }
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok) {
    const error = z.object({ error: z.object({ code: z.string(), message: z.string(), fieldErrors: z.record(z.string(),z.string()).optional() }) }).safeParse(body);
    if (response.status === 401) {
      queryClient.setQueryData(sessionKey, null);
    }
    throw new ApiFailure(response.status, error.success ? error.data.error.code : 'REQUEST_ERROR',
      error.success ? error.data.error.message : 'The request could not be completed.', error.success ? error.data.error.fieldErrors : undefined,
      /^[0-9a-f-]{36}$/i.test(response.headers.get('x-request-id') ?? '') ? response.headers.get('x-request-id') ?? undefined : undefined);
  }
  const parsed = schema.safeParse(body);
  if (!parsed.success) throw new ApiFailure(502, 'INVALID_RESPONSE', 'The service returned an invalid response.');
  return parsed.data;
}
export function useBusinessMutation() {
  const session = useSession();
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ path, method = 'POST', body }: { path: string; method?: string; body?: unknown }) => {
      if (!session.data) throw new ApiFailure(401, 'UNAUTHENTICATED', 'Please sign in again.');
      const headers: Record<string,string> = { 'X-CSRF-Token': session.data.csrfToken };
      if (body instanceof File) headers['Content-Type'] = body.type;
      else if (body !== undefined) headers['Content-Type'] = 'application/json';
      return request(path, z.unknown(), { method, headers, body: body instanceof File ? body : body === undefined ? undefined : JSON.stringify(body) });
    },
    onSuccess: async () => { await client.invalidateQueries({ queryKey: ['business'] }); },
  });
}
export function queryString(values: Record<string,string | number | undefined>): string {
  const params = new URLSearchParams();
  Object.entries(values).forEach(([key,value]) => { if (value !== undefined && value !== '' && value !== 'all') params.set(key,String(value)); });
  return '?' + params.toString();
}
export function money(value: string | null | undefined): string {
  return value == null ? '—' : new Intl.NumberFormat('en-PH', { style: 'currency', currency: 'PHP', minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(Number(value));
}
export function dateTime(value: string): string {
  return new Intl.DateTimeFormat('en-PH', { timeZone: 'Asia/Manila', dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value));
}
export function manilaToday(): string {
  const parts = new Intl.DateTimeFormat('en', { timeZone: 'Asia/Manila', year: 'numeric', month: '2-digit', day: '2-digit' }).formatToParts(new Date());
  const part = (type: string) => parts.find(p => p.type === type)?.value;
  return part('year') + '-' + part('month') + '-' + part('day');
}
export function useDebounced(value: string): string {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(value), 300);
    return () => window.clearTimeout(timer);
  }, [value]);
  return debounced;
}
