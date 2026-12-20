import { z } from 'zod';

const sessionSchema = z.object({
  user: z.object({ id: z.string(), email: z.string(), displayName: z.string().nullable() }),
  csrfToken: z.string(),
});
export type Session = z.infer<typeof sessionSchema>;
export type LoginRequest = { email: string; password: string };
export class ApiFailure extends Error {
  constructor(public readonly status: number, public readonly code: string, message: string, public readonly fieldErrors: Record<string,string> = {}, public readonly requestId?: string) {
    super(message);
  }
}
async function request(path: string, options: RequestInit = {}) {
  let response: Response;
  try {
    response = await fetch('/api/v1/auth' + path, {
      ...options, credentials: 'same-origin',
      headers: { ...options.headers },
    });
  } catch {
    throw new ApiFailure(0, 'NETWORK_ERROR', 'Unable to reach HSI. Please try again.');
  }
  if (!response.ok) {
    const body: unknown = await response.json().catch(() => null);
    const parsed = z.object({ error: z.object({ code: z.string(), message: z.string() }) }).safeParse(body);
    throw new ApiFailure(response.status, parsed.success ? parsed.data.error.code : 'REQUEST_ERROR',
      parsed.success ? parsed.data.error.message : 'The request could not be completed.');
  }
  return response;
}
async function readSession(response: Response): Promise<Session> {
  const body: unknown = await response.json();
  const parsed = sessionSchema.safeParse(body);
  if (!parsed.success) throw new ApiFailure(502, 'INVALID_RESPONSE', 'The service returned an invalid response.');
  return parsed.data;
}
export async function getSession(signal: AbortSignal): Promise<Session | null> {
  try { return await readSession(await request('/session', { signal })); }
  catch (error) {
    if (error instanceof ApiFailure && error.status === 401) return null;
    throw error;
  }
}
export async function signIn(data: LoginRequest): Promise<Session> {
  return readSession(await request('/login', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(data),
  }));
}
export async function signOut(csrfToken: string): Promise<void> {
  await request('/logout', { method: 'POST', headers: { 'X-CSRF-Token': csrfToken } });
}
export function errorMessage(error: unknown): string {
  return error instanceof ApiFailure ? error.message : 'The request could not be completed. Please try again.';
}

export async function changePassword(csrfToken:string,currentPassword:string,newPassword:string):Promise<void> {
  await request('/change-password',{method:'POST',headers:{'Content-Type':'application/json','X-CSRF-Token':csrfToken},
    body:JSON.stringify({currentPassword,newPassword})});
}
