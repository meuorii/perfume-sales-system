export type Preference = 'dark' | 'light' | 'system';
export type ResolvedTheme = 'dark' | 'light';
type ThemeStorage = Pick<Storage, 'getItem' | 'setItem'>;
const storageKey = 'hsi-theme';

export function readThemePreference(storage: ThemeStorage): Preference {
  try {
    const value = storage.getItem(storageKey);
    return value === 'light' || value === 'system' ? value : 'dark';
  } catch { return 'dark'; }
}
export function saveThemePreference(storage: ThemeStorage, preference: Preference) {
  try { storage.setItem(storageKey, preference); } catch { /* Preferences are optional. */ }
}
export function resolveTheme(preference: Preference, systemLight: boolean): ResolvedTheme {
  return preference === 'system' ? (systemLight ? 'light' : 'dark') : preference;
}
export function oppositeTheme(theme: ResolvedTheme): ResolvedTheme {
  return theme === 'dark' ? 'light' : 'dark';
}
