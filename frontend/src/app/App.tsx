import { lazy, Suspense } from 'react';
import { createBrowserRouter, RouterProvider, Navigate, Route, Routes, useNavigate } from 'react-router';
import { MotionConfig } from 'motion/react';
import { QueryClientProvider } from '@tanstack/react-query';
import { ThemeProvider, useTheme } from './theme';
import { SignIn } from '../features/auth/SignIn';
import { queryClient, useSession, useSignOut } from '../features/auth/queries';
import { errorMessage } from '../features/auth/api';
import { Workspace } from '../features/workspace/Workspace';
import { Button } from '../components/ui/controls';
import { ToastHost } from '../components/ui/overlays';
import { PublicHome, PublicNotFound, PublicShell, ScentCatalog, ScentDetail } from '../features/scents/PublicPages';

const Preview = import.meta.env.DEV ? lazy(() => import('../dev/ComponentPreview')) : null;
function SessionLoading() {
  return <main className="page-container" role="status">Checking your session…</main>;
}
function SessionUnavailable({ retry }: { retry: () => void }) {
  return <main className="page-container"><p role="alert">Unable to verify your session.</p>
    <Button variant="outline" onClick={retry}>Try again</Button></main>;
}
function LoginRoute() {
  const session = useSession();
  if (session.isPending) return <SessionLoading />;
  if (session.isError) return <SessionUnavailable retry={() => { void session.refetch(); }} />;
  return session.data ? <Navigate to="/dashboard" replace /> : <SignIn />;
}
function ProtectedWorkspace() {
  const session = useSession();
  const logout = useSignOut();
  const navigate = useNavigate();
  if (session.isPending) return <SessionLoading />;
  if (session.isError) return <SessionUnavailable retry={() => { void session.refetch(); }} />;
  if (!session.data) return <Navigate to="/login" replace />;
  const csrf = session.data.csrfToken;
  return <Workspace signingOut={logout.isPending} error={logout.isError ? errorMessage(logout.error) : undefined}
    onSignOut={() => logout.mutate(csrf, { onSuccess: () => navigate('/login', { replace: true }) })} />;
}
function RoutesWithTheme() {
  const { theme } = useTheme();
  return <>
    <Routes>
      <Route path="/" element={<PublicShell><PublicHome /></PublicShell>} />
      <Route path="/scents" element={<PublicShell><ScentCatalog /></PublicShell>} />
      <Route path="/scents/:slug" element={<PublicShell><ScentDetail /></PublicShell>} />
      <Route path="/login" element={<LoginRoute />} />
      {['dashboard', 'inventory', 'sales', 'expenses', 'reports', 'settings', 'scent-guides'].map(section =>
        <Route key={section} path={'/' + section} element={<ProtectedWorkspace />} />)}
      {Preview && <Route path="/__preview/*" element={<Suspense fallback={<p>Loading preview…</p>}><Preview /></Suspense>} />}
      <Route path="*" element={<PublicShell><PublicNotFound /></PublicShell>} />
    </Routes>
    <ToastHost theme={theme} />
  </>;
}
const router = createBrowserRouter([{ path:'*', element:<RoutesWithTheme /> }]);
export function App() {
  return <MotionConfig reducedMotion="user"><ThemeProvider><QueryClientProvider client={queryClient}>
    <RouterProvider router={router} />
  </QueryClientProvider></ThemeProvider></MotionConfig>;
}

