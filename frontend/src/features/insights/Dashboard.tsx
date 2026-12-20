import { currencyNumber } from './api';
import { useState, type CSSProperties } from 'react';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { Link } from 'react-router';
import type { ColumnDef } from '@tanstack/react-table';
import { PageHeading } from '../../components/layout/AppShell';
import { ViewportReveal } from '../../components/motion/patterns';
import { AnalyticsChart } from '../../components/ui/charts';
import { EmptyState, StatusBadge, type Status } from '../../components/ui/content';
import { UtilityTable } from '../../components/ui/table';
import { dateTime, money, saleSchema, type Sale } from '../business/api';
import { errorMessage } from '../auth/api';
import { z } from 'zod';
import { bucketSchema, performanceSchema, periodPath, request, summarySchema } from './api';
import { PeriodControl } from './PeriodControl';
import { usePeriod } from './usePeriod';
import { FinancialMetrics, QueryError } from './shared';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { queryPresentation } from '../../components/motion/lifecycle';
import { PagePart, ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady } from '../../components/motion/pageMotion';
import { entranceDelay } from '../../components/motion/lifecycle';
const statuses:Record<string,Status>={pending:'Pending',completed:'Completed',cancelled:'Cancelled',voided:'Voided'};
const methods:Record<string,string>={cash:'Cash',gcash:'GCash',bank:'Manual bank transfer'};
const columns:ColumnDef<Sale,unknown>[]=[
  {header:'Sale reference',cell:({row})=><Link className="text-link" to={'/sales?detail='+row.original.id}>{row.original.reference.slice(0,14)}…</Link>},
  {header:'Date',cell:({row})=>dateTime(row.original.completedAt??row.original.createdAt)},
  {header:'Payment',cell:({row})=>methods[row.original.paymentMethod]},
  {header:'Total',meta:{numeric:true},cell:({row})=>money(row.original.total)},
  {header:'Status',cell:({row})=><StatusBadge status={statuses[row.original.status]} />},
  {header:'Actions',cell:({row})=><Link className="button button-outline button-compact" to={'/sales?detail='+row.original.id}>View sale</Link>},
];
function BestSellerList({ items }: { items: z.infer<typeof performanceSchema>[] }) {
  const [initialIds] = useState(() => new Set(items.map(item => item.productId)));
  if (!items.length) return <EmptyState title="No completed sales" description="Best sellers will appear when sales are completed in this period." />;
  return <ol className="ranking-list">{items.map((item, index) => <li key={item.productId}
    className={initialIds.has(item.productId) ? 'ranking-enter' : undefined}
    style={{ '--rank-delay': entranceDelay('secondary') + Math.min(index, 1) * 60 + 'ms' } as CSSProperties}>
    <span className="muted numeric">{index+1}</span><div><strong>{item.productName}</strong><p className="help">{item.units} units sold</p></div>
  </li>)}</ol>;
}
export function Dashboard() {
  const state=usePeriod(), p=state.period;
  const get=<T,>(path:string,schema:z.ZodType<T>)=>request(periodPath(path,p),schema);
  const summary=useQuery({queryKey:['business','dashboard','summary',p],queryFn:()=>get('/dashboard/summary',summarySchema),enabled:state.valid,placeholderData:keepPreviousData});
  const revenue=useQuery({queryKey:['business','dashboard','revenue',p],queryFn:()=>get('/dashboard/revenue',bucketSchema),enabled:state.valid,placeholderData:keepPreviousData});
  const best=useQuery({queryKey:['business','dashboard','best',p],queryFn:()=>get('/dashboard/best-sellers',z.array(performanceSchema)),enabled:state.valid,placeholderData:keepPreviousData});
  const recent=useQuery({queryKey:['business','dashboard','recent',p],queryFn:()=>get('/dashboard/recent-sales',z.array(saleSchema)),enabled:state.valid,placeholderData:keepPreviousData});
  const ready=usePageReady(!state.valid || !summary.isPending);
  return <>
    <div className="business-heading"><PageHeading title="Dashboard" description="Financial overview" /><ToolbarMotion><PeriodControl state={state} /></ToolbarMotion></div>
    {!state.valid ? null : <>
      <QueryFeedback query={summary} label="Summary" />
      {queryPresentation(summary).failed ? <QueryError error={errorMessage(summary.error)} retry={()=>{void summary.refetch();}} /> : <FinancialMetrics data={summary.data} loading={!ready || queryPresentation(summary).loading} stagger />}
      <div className="insight-chart-grid">
        <PagePart phase="chart"><QueryFeedback query={revenue} label="Revenue chart" /><AnalyticsChart title="Revenue overview" kind="area" seriesLabels={['Revenue']} formatValue={currencyNumber}
          loading={!ready || queryPresentation(revenue).loading} error={queryPresentation(revenue).failed?errorMessage(revenue.error):undefined}
          data={!ready || (summary.isPlaceholderData===revenue.isPlaceholderData && summary.data?.completedSales===0)?[]:(revenue.data??[]).map(b=>({label:b.label,primary:Number(b.revenue)}))} /></PagePart>
        <ViewportReveal><section className="content-card business-panel"><h2>Best sellers</h2>
          <QueryFeedback query={best} label="Best sellers" />
          {!ready || queryPresentation(best).loading ? <div className="ranking-placeholder" aria-hidden><span className="skeleton sk-line" /><span className="skeleton sk-line" /><span className="skeleton sk-line" /></div> : queryPresentation(best).failed ? <QueryError error={errorMessage(best.error)} retry={()=>{void best.refetch();}} /> :
            <BestSellerList items={best.data ?? []} />}
        </section></ViewportReveal>
      </div>
      <div className="insight-section"><ViewportReveal phase="recent"><QueryFeedback query={recent} label="Recent sales" /><UtilityTable title="Recent sales" description="Sales created in the selected period." data={ready ? recent.data??[] : []} columns={columns}
        search="" onSearch={()=>{}} sorting={[]} onSorting={()=>{}} server hideSearch loading={!ready || queryPresentation(recent).loading} error={queryPresentation(recent).failed?errorMessage(recent.error):undefined}
        toolbar={<Link className="button button-outline button-compact" to="/sales">View sales</Link>} /></ViewportReveal></div>
    </>}
  </>;
}
