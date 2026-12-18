import { QueryClient, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { getSession, signIn, signOut, type LoginRequest } from './api';

export const queryClient = new QueryClient({
  defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
});
export const sessionKey = ['auth', 'session'] as const;
export function useSession() {
  return useQuery({ queryKey: sessionKey, queryFn: ({ signal }) => getSession(signal), staleTime: 60_000 });
}
export function useSignIn() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (data: LoginRequest) => signIn(data),
    gcTime: 0,
    onSuccess: async session => {
      await client.cancelQueries({ queryKey: sessionKey });
      client.setQueryData(sessionKey, session);
    },
  });
}
export function useSignOut() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (csrfToken: string) => signOut(csrfToken),
    onSuccess: async () => {
      await client.cancelQueries();
      client.clear();
      client.setQueryData(sessionKey, null);
    },
  });
}
