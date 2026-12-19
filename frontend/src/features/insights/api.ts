import { z } from 'zod';
import { request, queryString, money } from '../business/api';
import type { Period } from './period';
const decimal = z.string();
export const summarySchema = z.object({ period: z.object({from:z.string(),to:z.string()}), revenue:decimal, cogs:decimal, grossProfit:decimal,
  operatingExpenses:decimal, netProfit:decimal, completedSales:z.number(), availableStock:z.number(), purchaseSpend:decimal });
export const bucketSchema = z.array(z.object({ label:z.string(), revenue:decimal, cogs:decimal, expenses:decimal }));
export const performanceSchema = z.object({productId:z.string(),productName:z.string(),units:z.number(),revenue:decimal,cogs:decimal,grossProfit:decimal});
export const performancePage = z.object({items:z.array(performanceSchema),total:z.number()});
export const inventorySchema = z.object({onHand:z.number(),reserved:z.number(),available:z.number(),knownValue:decimal,unknownProducts:z.number(),complete:z.boolean()});
export const categories = [
  {value:'packaging',label:'Packaging'},{value:'marketing',label:'Marketing'},{value:'supplies',label:'Supplies'},
  {value:'transportation',label:'Transportation'},{value:'other',label:'Other'},
] as const;
export const expenseSchema = z.object({id:z.string(),description:z.string(),category:z.enum(['packaging','marketing','supplies','transportation','other']),
  amount:decimal,expenseDate:z.string(),notes:z.string().nullable(),status:z.enum(['active','voided']),voidReason:z.string().nullable(),
  voidedAt:z.string().nullable(),createdAt:z.string(),updatedAt:z.string(),version:z.number()});
export type Expense = z.infer<typeof expenseSchema>;
export const expensePage = z.object({items:z.array(expenseSchema),total:z.number(),activeTotal:decimal,activeCount:z.number()});
export const businessSettings = z.object({businessName:z.string(),contactNumber:z.string().nullable(),contactEmail:z.string().nullable(),businessAddress:z.string().nullable(),version:z.number()});
export const receiptSettings = z.object({receiptName:z.string().nullable(),receiptShowContacts:z.boolean(),receiptFooter:z.string().nullable(),version:z.number()});
export function periodPath(path:string,p:Period,extra:Record<string,string|number|undefined>={}) {
  return path + queryString({...p,...extra});
}
export async function downloadReport(path:string, filename:string) {
  const response = await fetch('/api/v1'+path,{credentials:'same-origin'});
  if (!response.ok) throw new Error('Export failed. Please try again.');
  const url=URL.createObjectURL(await response.blob());
  const a=document.createElement('a');a.href=url;a.download=filename;a.click();
  window.setTimeout(()=>URL.revokeObjectURL(url),1000);
}
export { request };

export const currencyNumber=(n:number)=>money(String(n));
