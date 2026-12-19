import { Bank, ChartLineUp, CurrencyCircleDollar, Package, ShoppingBag } from '@phosphor-icons/react';
import { StatisticsCard } from '../../components/ui/content';
import type { z } from 'zod';
import { currencyNumber, type summarySchema } from './api';
type Summary = z.infer<typeof summarySchema>;
export function FinancialMetrics({data,loading,report=false}:{data?:Summary;loading:boolean;report?:boolean}) {
  return <div className="insight-metrics">
    <StatisticsCard label="Revenue" icon={CurrencyCircleDollar} value={data?Number(data.revenue):undefined} format={currencyNumber} loading={loading} spotlight />
    {report ? <>
      <StatisticsCard label="COGS" icon={Package} value={data?Number(data.cogs):undefined} format={currencyNumber} loading={loading} />
      <StatisticsCard label="Gross profit" icon={ChartLineUp} value={data?Number(data.grossProfit):undefined} format={currencyNumber} loading={loading} />
      <StatisticsCard label="Net profit" icon={Bank} value={data?Number(data.netProfit):undefined} format={currencyNumber} loading={loading} />
    </> : <>
      <StatisticsCard label="Net profit" icon={ChartLineUp} value={data?Number(data.netProfit):undefined} format={currencyNumber} loading={loading} spotlight />
      <StatisticsCard label="Completed sales" icon={ShoppingBag} value={data?.completedSales} loading={loading} spotlight />
      <StatisticsCard label="Available stock · current" icon={Package} value={data?.availableStock} loading={loading} spotlight />
    </>}
  </div>;
}
export function QueryError({error,retry}:{error:string;retry:()=>void}) {
  return <div className="content-card business-panel" role="alert"><p>{error}</p><button className="button button-outline" onClick={retry}>Retry</button></div>;
}
