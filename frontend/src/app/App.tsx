import { lazy, Suspense } from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router';
import { MotionConfig } from 'motion/react';
import { ThemeProvider, useTheme } from './theme';
import { SignIn } from '../features/auth/SignIn';
import { ToastHost } from '../components/ui/overlays';

const Preview = import.meta.env.DEV ? lazy(() => import('../dev/ComponentPreview')) : null;
function RoutesWithTheme() {
  const { theme } = useTheme();
  return <>
    <Routes>
      <Route path="/login" element={<SignIn />} />
      {Preview && <Route path="/__preview/*" element={<Suspense fallback={<p>Loading preview…</p>}><Preview /></Suspense>} />}
      <Route path="*" element={<Navigate to="/login" replace />} />
    </Routes>
    <ToastHost theme={theme} />
  </>;
}
export function App() {
  return <MotionConfig reducedMotion="user"><ThemeProvider><BrowserRouter><RoutesWithTheme /></BrowserRouter></ThemeProvider></MotionConfig>;
}

