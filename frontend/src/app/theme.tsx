import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';
import { Monitor, Moon, Sun } from '@phosphor-icons/react';
import { Select } from '@base-ui/react/select';
import { CaretDown, Check } from '@phosphor-icons/react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { timing, ease } from '../components/motion/patterns';

export type Preference = 'dark' | 'light' | 'system';
type ThemeContextValue = { preference: Preference; theme: 'dark' | 'light'; setPreference: (p: Preference) => void };
const ThemeContext = createContext<ThemeContextValue | null>(null);
function readPreference(): Preference {
  try { const p = localStorage.getItem('hsi-theme'); return p === 'light' || p === 'system' ? p : 'dark'; } catch { return 'dark'; }
}
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [preference, update] = useState<Preference>(readPreference);
  const [systemLight, setSystemLight] = useState(() => matchMedia('(prefers-color-scheme: light)').matches);
  const theme = preference === 'system' ? (systemLight ? 'light' : 'dark') : preference;
  useEffect(() => {
    const media = matchMedia('(prefers-color-scheme: light)');
    const change = () => setSystemLight(media.matches);
    media.addEventListener('change', change);
    return () => media.removeEventListener('change', change);
  }, []);
  useEffect(() => { document.documentElement.dataset.theme = theme; }, [theme]);
  function setPreference(p: Preference) {
    update(p);
    try { localStorage.setItem('hsi-theme', p); } catch { /* Preferences are optional. */ }
  }
  return <ThemeContext.Provider value={{ preference, theme, setPreference }}>{children}</ThemeContext.Provider>;
}
export function useTheme() {
  const context = useContext(ThemeContext);
  if (!context) throw new Error('useTheme requires ThemeProvider');
  return context;
}
const options = [{ value: 'dark', label: 'Dark', icon: Moon }, { value: 'light', label: 'Light', icon: Sun }, { value: 'system', label: 'System', icon: Monitor }] as const;
export function ThemeControl() {
  const { preference, theme, setPreference } = useTheme();
  const reduced = useReducedMotion();
  const Icon = theme === 'dark' ? Moon : Sun;
  return <Select.Root value={preference} onValueChange={v => { if (v) setPreference(v); }} items={options}>
    <Select.Trigger className="theme-trigger" aria-label="Appearance preference">
      <span className="theme-morph"><AnimatePresence initial={false}>
        <motion.span key={theme} initial={reduced ? false : { opacity: 0, rotate: -25, scale: .85 }}
          animate={{ opacity: 1, rotate: 0, scale: 1 }} exit={{ opacity: 0, rotate: 25, scale: .85 }}
          transition={{ duration: reduced ? 0 : timing.theme, ease }}><Icon className="theme-icon" size={19} aria-hidden /></motion.span>
      </AnimatePresence></span><span className="appearance-label">Appearance</span><Select.Icon><CaretDown size={14} /></Select.Icon>
    </Select.Trigger>
    <Select.Portal><Select.Positioner sideOffset={8} align="end" className="select-positioner">
      <Select.Popup className="select-popup"><Select.List>
        {options.map(({ value, label, icon: ItemIcon }) => <Select.Item key={value} value={value} className="select-item">
          <span className="inline-icon"><ItemIcon size={18} aria-hidden /><Select.ItemText>{label}</Select.ItemText></span>
          <Select.ItemIndicator><Check size={16} /></Select.ItemIndicator>
        </Select.Item>)}
      </Select.List></Select.Popup>
    </Select.Positioner></Select.Portal>
  </Select.Root>;
}

