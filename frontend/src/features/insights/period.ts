export type Preset = 'today' | 'week' | 'month' | 'year' | 'custom';
export type Period = { from: string; to: string };
const iso = (d: Date) => d.toISOString().slice(0, 10);
export function presetPeriod(preset: Exclude<Preset, 'custom'>, today: string): Period {
  const d = new Date(today + 'T00:00:00Z');
  const year = d.getUTCFullYear(), month = d.getUTCMonth();
  if (preset === 'today') return { from: today, to: today };
  if (preset === 'week') {
    const start = new Date(d); start.setUTCDate(d.getUTCDate() - (d.getUTCDay() + 6) % 7);
    const end = new Date(start); end.setUTCDate(start.getUTCDate() + 6);
    return { from: iso(start), to: iso(end) };
  }
  if (preset === 'month') return { from: iso(new Date(Date.UTC(year, month, 1))), to: iso(new Date(Date.UTC(year, month + 1, 0))) };
  return { from: iso(new Date(Date.UTC(year, 0, 1))), to: iso(new Date(Date.UTC(year, 11, 31))) };
}
export function validPeriod(p: Period): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(p.from) || !/^\d{4}-\d{2}-\d{2}$/.test(p.to)) return false;
  const a = new Date(p.from + 'T00:00:00Z'), b = new Date(p.to + 'T00:00:00Z');
  return Number.isFinite(a.getTime()) && Number.isFinite(b.getTime()) && iso(a) === p.from && iso(b) === p.to
    && p.from >= '2000-01-01' && p.to <= '2100-12-31' && b >= a && b.getTime() - a.getTime() <= 3660 * 86400000;
}
