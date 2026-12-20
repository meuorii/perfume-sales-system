import { currencyNumber } from './api';
import { useState } from 'react';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { queryPresentation } from '../../components/motion/lifecycle';
import type { ColumnDef } from '@tanstack/react-table';
import { z } from 'zod';
import { DownloadSimple } from '@phosphor-icons/react';
import { PageHeading } from '../../components/layout/AppShell';
import { ViewportReveal } from '../../components/motion/patterns';
import { PagePart, ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady, usePagePart } from '../../components/motion/pageMotion';
import { Button, PrecisionSelect } from '../../components/ui/controls';
import { Pagination } from '../../components/ui/content';
import { AnalyticsChart } from '../../components/ui/charts';
import { UtilityTable } from '../../components/ui/table';
import { notify } from '../../components/ui/overlays';
import { money } from '../business/api';
import { errorMessage } from '../auth/api';
import { bucketSchema, downloadReport, inventorySchema, performancePage, performanceSchema, periodPath, request, summarySchema } from './api';
import { PeriodControl } from './PeriodControl';
import { usePeriod } from './usePeriod';
import { FinancialMetrics, QueryError } from './shared';
type Performance=z.infer<typeof performanceSchema>;
const columns:ColumnDef<Performance,unknown>[]=[
  {header:'Product',accessorKey:'productName'}, {header:'Units sold',accessorKey:'units',meta:{numeric:true}},
  {header:'Revenue',cell:({row})=>money(row.original.revenue),meta:{numeric:true}},
  {header:'COGS',cell:({row})=>money(row.original.cogs),meta:{numeric:true}},
  {header:'Gross profit',cell:({row})=>money(row.original.grossProfit),meta:{numeric:true}},
];
export function Reports() {
  const state=usePeriod(),p=state.period;
  const [page,setPage]=useState(1),[sort,setSort]=useState('units'),[exporting,setExporting]=useState(false);
  const summary=useQuery({queryKey:['business','reports','summary',p],queryFn:()=>request(periodPath('/reports/financial',p),summarySchema),enabled:state.valid,placeholderData:keepPreviousData});
  const chart=useQuery({queryKey:['business','reports','chart',p],queryFn:()=>request(periodPath('/dashboard/revenue',p),bucketSchema),enabled:state.valid,placeholderData:keepPreviousData});
  const products=useQuery({queryKey:['business','reports','products',p,page,sort],queryFn:()=>request(periodPath('/reports/products',p,{page,sort}),performancePage),enabled:state.valid,placeholderData:keepPreviousData});
  const inventory=useQuery({queryKey:['business','reports','inventory'],queryFn:()=>request('/reports/inventory',inventorySchema)});
  const ready=usePageReady(!state.valid || !summary.isPending);
  const inventoryPart=usePagePart('secondary');
  async function exportCsv(kind:'financial'|'products') {
    setExporting(true);
    try {await downloadReport(periodPath('/reports/'+kind+'.csv',p,kind==='products'?{sort}:{}),'hsi-'+kind+'.csv');notify('success','CSV exported');}
    catch(e){notify('error',e instanceof Error?e.message:'Export failed.');} finally {setExporting(false);}
  }
  return <>
    <div className="business-heading"><PageHeading title="Reports" description="Financial performance and inventory valuation" />
      <ToolbarMotion><PeriodControl state={state} /></ToolbarMotion></div>
    {state.valid && <>
      <QueryFeedback query={summary} label="Financial summary" />
      {queryPresentation(summary).failed?<QueryError error={errorMessage(summary.error)} retry={()=>{void summary.refetch();}} />:<FinancialMetrics data={summary.data} loading={!ready || queryPresentation(summary).loading} report />}
      {summary.data && <p className="report-reconciliation numeric">Operating expenses {money(summary.data.operatingExpenses)} · Gross profit less expenses equals net profit.</p>}
      <PagePart phase="chart"><QueryFeedback query={chart} label="Financial chart" /><AnalyticsChart title="Financial performance" kind="bar" seriesLabels={['Revenue','COGS','Operating expenses']} formatValue={currencyNumber}
        loading={!ready || queryPresentation(chart).loading} error={queryPresentation(chart).failed?errorMessage(chart.error):undefined}
        data={(!ready ? [] : chart.data??[]).map(b=>({label:b.label,primary:Number(b.revenue),secondary:Number(b.cogs),tertiary:Number(b.expenses)}))} /></PagePart>
      <div className="insight-section"><ViewportReveal phase="recent"><QueryFeedback query={products} label="Product performance" />
        <UtilityTable title="Product performance" description="Recognized sales, including archived products." data={products.data?.items??[]} columns={columns}
          search="" onSearch={()=>{}} sorting={[]} onSorting={()=>{}} server hideSearch loading={!ready || queryPresentation(products).loading}
          error={queryPresentation(products).failed?errorMessage(products.error):undefined}
          toolbar={<PrecisionSelect label="Sort by" value={sort} onChange={v=>{setSort(v);setPage(1);}} options={[
            {value:'units',label:'Units sold'},{value:'revenue',label:'Revenue'},{value:'cogs',label:'COGS'},{value:'profit',label:'Gross profit'},{value:'name',label:'Name'}]} />} /></ViewportReveal>
        {products.data && !products.isPlaceholderData && <Pagination page={page} total={Math.ceil(products.data.total/20)} onChange={setPage} />}
      </div>
      <PagePart phase="recent" className="control-row"><Button variant="outline" disabled={exporting} onClick={()=>{void exportCsv('financial');}}><DownloadSimple size={18}/> Export financial CSV</Button>
        <Button variant="outline" disabled={exporting} onClick={()=>{void exportCsv('products');}}>Export products CSV</Button></PagePart>
    </>}
    <section {...inventoryPart} className="content-card business-panel insight-section lift"><h2>Inventory valuation</h2><p className="help">Current snapshot, including archived stock.</p>
      <QueryFeedback query={inventory} label="Inventory valuation" />
      {!ready ? <p role="status">Loading inventory…</p> : !inventory.data ? inventory.isPending?<p role="status">Loading inventory…</p>:<QueryError error={errorMessage(inventory.error)} retry={()=>{void inventory.refetch();}} />:
        <dl className="business-dl"><div><dt>On hand</dt><dd>{inventory.data.onHand}</dd></div><div><dt>Reserved</dt><dd>{inventory.data.reserved}</dd></div>
          <div><dt>Available</dt><dd>{inventory.data.available}</dd></div><div><dt>Inventory value</dt><dd>{inventory.data.complete?money(inventory.data.knownValue):'Unavailable · missing costs'}</dd></div></dl>}
      {summary.data && <p className="numeric">Recorded inventory purchases in period · {money(summary.data.purchaseSpend)}</p>}
      <p className="help">Capital recovery percentage is unavailable without a recorded initial capital amount.</p>
    </section>
  </>;
}
