import { useId } from 'react';
import { useReducedMotion } from 'motion/react';
import { Area, AreaChart, Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';
import { EmptyState, Skeleton } from './content';
import { timing } from '../motion/patterns';

export type ChartPoint = { label: string; primary: number; secondary?: number };
export function AnalyticsChart({ title, data, kind, loading, error, formatValue = String }: {
  title: string; data: ChartPoint[]; kind: 'area' | 'bar'; loading?: boolean; error?: string; formatValue?: (n: number) => string;
}) {
  const id = useId().replace(/:/g, '');
  const reduced = useReducedMotion();
  const tooltipStyle = { background: 'var(--surface-floating)', color: 'var(--foreground)', border: '1px solid var(--border-strong)', borderRadius: 10, boxShadow: 'var(--shadow-md)' };
  const axis = { stroke: 'var(--muted-foreground)', fontSize: 12, tickLine: false, axisLine: false };
  const axes = <><CartesianGrid vertical={false} stroke="var(--divider)" /><XAxis dataKey="label" {...axis} /><YAxis {...axis} tickFormatter={formatValue} width={72} />
    <Tooltip contentStyle={tooltipStyle} labelStyle={{ color: 'var(--foreground)' }} formatter={v => formatValue(Number(v))} /></>;
  const animation = { isAnimationActive: !reduced, animationDuration: timing.chart * 1000 };
  return <section className="content-card chart-card"><h3>{title}</h3>
    {loading ? <Skeleton className="chart-skeleton" /> : error ? <EmptyState title="Chart unavailable" description={error} error /> :
      data.length === 0 ? <EmptyState title="No chart data" description="There are no values to display." /> : <>
        <div className="chart-visual" role="img" aria-label={title + '. ' + data.map(d => d.label + ': ' + formatValue(d.primary) + (d.secondary === undefined ? '' : ', ' + formatValue(d.secondary))).join('; ')}>
          <ResponsiveContainer width="100%" height={250}>
            {kind === 'area' ? <AreaChart data={data} margin={{ top: 16, right: 12, bottom: 4, left: 0 }}>
              <defs><linearGradient id={id} x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stopColor="var(--chart-primary)" stopOpacity={.28} /><stop offset="100%" stopColor="var(--chart-primary)" stopOpacity={.02} /></linearGradient></defs>
              {axes}<Area type="linear" dataKey="primary" name="Primary" stroke="var(--chart-primary)" strokeWidth={2} fill={'url(#' + id + ')'} activeDot={{ r: 4 }} {...animation} />
            </AreaChart> : <BarChart data={data} margin={{ top: 16, right: 12, bottom: 4, left: 0 }} barGap={4}>
              {axes}<Bar dataKey="primary" name="Primary" fill="var(--chart-primary)" radius={[4, 4, 0, 0]} {...animation} />
              <Bar dataKey="secondary" name="Secondary" fill="var(--chart-secondary)" radius={[4, 4, 0, 0]} {...animation} />
            </BarChart>}
          </ResponsiveContainer>
        </div>
        {kind === 'bar' && <div className="chart-legend"><span>Primary</span><span>Secondary</span></div>}
      </>}
  </section>;
}

