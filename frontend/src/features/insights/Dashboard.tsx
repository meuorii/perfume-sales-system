import { currencyNumber } from './api';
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
export function Dashboard() {
  const state=usePeriod(), p=state.period;
  const get=<T,>(path:string,schema:z.ZodType<T>)=>request(periodPath(path,p),schema);
  const summary=useQuery({queryKey:['business','dashboard','summary',p],queryFn:()=>get('/dashboard/summary',summarySchema),enabled:state.valid,placeholderData:keepPreviousData});
  const revenue=useQuery({queryKey:['business','dashboard','revenue',p],queryFn:()=>get('/dashboard/revenue',bucketSchema),enabled:state.valid});
  const best=useQuery({queryKey:['business','dashboard','best',p],queryFn:()=>get('/dashboard/best-sellers',z.array(performanceSchema)),enabled:state.valid});
  const recent=useQuery({queryKey:['business','dashboard','recent',p],queryFn:()=>get('/dashboard/recent-sales',z.array(saleSchema)),enabled:state.valid});
  return <>
    <div className="business-heading"><PageHeading title="Dashboard" description="Financial overview" /><PeriodControl state={state} /></div>
    {!state.valid ? null : <>
      {summary.isError ? <QueryError error={errorMessage(summary.error)} retry={()=>{void summary.refetch();}} /> : <FinancialMetrics data={summary.data} loading={summary.isPending} stagger />}
      <div className="insight-chart-grid">
        <AnalyticsChart title="Revenue overview" kind="area" seriesLabels={['Revenue']} formatValue={currencyNumber}
          loading={revenue.isPending} error={revenue.isError?errorMessage(revenue.error):undefined}
          data={summary.data?.completedSales===0?[]:(revenue.data??[]).map(b=>({label:b.label,primary:Number(b.revenue)}))} />
        <ViewportReveal><section className="content-card business-panel"><h2>Best sellers</h2>
          {best.isPending ? <p role="status">Loading products…</p> : best.isError ? <QueryError error={errorMessage(best.error)} retry={()=>{void best.refetch();}} /> :
            !best.data.length ? <EmptyState title="No completed sales" description="Best sellers will appear when sales are completed in this period." /> :
            <ol className="ranking-list">{best.data.map((v,i)=><li key={v.productId}><span className="muted numeric">{i+1}</span>
              <div><strong>{v.productName}</strong><p className="help">{v.units} units sold</p></div></li>)}</ol>}
        </section></ViewportReveal>
      </div>
      <div className="insight-section"><ViewportReveal><UtilityTable title="Recent sales" description="Sales created in the selected period." data={recent.data??[]} columns={columns}
        search="" onSearch={()=>{}} sorting={[]} onSorting={()=>{}} server hideSearch loading={recent.isPending} error={recent.isError?errorMessage(recent.error):undefined}
        toolbar={<Link className="button button-outline button-compact" to="/sales">View sales</Link>} /></ViewportReveal></div>
    </>}
  </>;
}
