import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { Moon, Sun } from '@phosphor-icons/react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { timing, ease } from '../components/motion/patterns';
import { oppositeTheme, readThemePreference, resolveTheme, saveThemePreference, type Preference, type ResolvedTheme } from './themePreference';

export type { Preference } from './themePreference';
type ThemeContextValue = { preference: Preference; theme: ResolvedTheme; setPreference: (p: Preference) => void };
const ThemeContext = createContext<ThemeContextValue | null>(null);
function readPreference(): Preference {
  try { return readThemePreference(localStorage); } catch { return 'dark'; }
}
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [preference, update] = useState<Preference>(readPreference);
  const [systemLight, setSystemLight] = useState(() => matchMedia('(prefers-color-scheme: light)').matches);
  const theme = resolveTheme(preference, systemLight);
  const previous = useRef(theme);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => {
    const media = matchMedia('(prefers-color-scheme: light)');
    const change = () => setSystemLight(media.matches);
    media.addEventListener('change', change);
    return () => media.removeEventListener('change', change);
  }, []);
  useLayoutEffect(() => {
    const root = document.documentElement;
    if (previous.current !== theme) {
      window.clearTimeout(timer.current);
      if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
        root.dataset.themeChanging = 'true';
        timer.current = window.setTimeout(() => { delete root.dataset.themeChanging; }, 400);
      } else delete root.dataset.themeChanging;
      previous.current = theme;
    }
    root.dataset.theme = theme;
  }, [theme]);
  useEffect(() => () => {
    window.clearTimeout(timer.current);
    delete document.documentElement.dataset.themeChanging;
  }, []);
  function setPreference(p: Preference) {
    update(p);
    try { saveThemePreference(localStorage, p); } catch { /* Storage may be unavailable. */ }
  }
  return <ThemeContext.Provider value={{ preference, theme, setPreference }}>{children}</ThemeContext.Provider>;
}
export function useTheme() {
  const context = useContext(ThemeContext);
  if (!context) throw new Error('useTheme requires ThemeProvider');
  return context;
}
export function ThemeControl() {
  const { theme, setPreference } = useTheme();
  const reduced = useReducedMotion();
  const Icon = theme === 'dark' ? Moon : Sun;
  const next = oppositeTheme(theme);
  const label = 'Switch to ' + next + ' theme';
  return <button type="button" className="theme-trigger" aria-label={label} title={label} onClick={() => setPreference(next)}>
    <span className="theme-morph" aria-hidden><AnimatePresence initial={false}>
      <motion.span key={theme} initial={reduced ? false : { opacity: 0, rotate: -25, scale: .85 }}
        animate={{ opacity: 1, rotate: 0, scale: 1 }} exit={{ opacity: 0, rotate: 25, scale: .85 }}
        transition={{ duration: reduced ? 0 : timing.sidebar, ease }}><Icon className="theme-icon" size={20} /></motion.span>
    </AnimatePresence></span>
  </button>;
}
