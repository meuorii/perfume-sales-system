import { Bank, ChartLineUp, CurrencyCircleDollar, Package, ShoppingBag } from '@phosphor-icons/react';
import { StatisticsCard } from '../../components/ui/content';
import { StaggerGroup } from '../../components/motion/patterns';
import type { z } from 'zod';
import { currencyNumber, type summarySchema } from './api';
type Summary = z.infer<typeof summarySchema>;
export function FinancialMetrics({data,loading,report=false,stagger=false}:{data?:Summary;loading:boolean;report?:boolean;stagger?:boolean}) {
  if (!report) {
    const cards = [
      <StatisticsCard key="revenue" label="Revenue" icon={CurrencyCircleDollar} value={data?Number(data.revenue):undefined} format={currencyNumber} loading={loading} spotlight />,
      <StatisticsCard key="profit" label="Net profit" icon={ChartLineUp} value={data?Number(data.netProfit):undefined} format={currencyNumber} loading={loading} spotlight />,
      <StatisticsCard key="sales" label="Completed sales" icon={ShoppingBag} value={data?.completedSales} loading={loading} spotlight />,
      <StatisticsCard key="stock" label="Available stock · current" icon={Package} value={data?.availableStock} loading={loading} spotlight />,
    ];
    return <div className="insight-metrics">{stagger && !loading ? <StaggerGroup>{cards}</StaggerGroup> : cards}</div>;
  }
  return <div className="insight-metrics">
    <StatisticsCard label="Revenue" icon={CurrencyCircleDollar} value={data?Number(data.revenue):undefined} format={currencyNumber} loading={loading} spotlight />
    <StatisticsCard label="COGS" icon={Package} value={data?Number(data.cogs):undefined} format={currencyNumber} loading={loading} spotlight />
    <StatisticsCard label="Gross profit" icon={ChartLineUp} value={data?Number(data.grossProfit):undefined} format={currencyNumber} loading={loading} spotlight />
    <StatisticsCard label="Net profit" icon={Bank} value={data?Number(data.netProfit):undefined} format={currencyNumber} loading={loading} spotlight />
  </div>;
}
export function QueryError({error,retry}:{error:string;retry:()=>void}) {
  return <div className="content-card business-panel" role="alert"><p>{error}</p><button className="button button-outline" onClick={retry}>Retry</button></div>;
}
