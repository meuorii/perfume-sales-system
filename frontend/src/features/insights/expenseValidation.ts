import { z } from 'zod';
import { currency } from '../products/validation.ts';
import { validPeriod } from './period.ts';
export const expenseFormSchema=z.object({
  description:z.string().trim().min(1,'Enter a description.').max(160),
  category:z.enum(['packaging','marketing','supplies','transportation','other']),
  amount:currency.refine(v=>Number(v)>0,'Amount must be positive.'),
  expenseDate:z.string().refine(v=>validPeriod({from:v,to:v}),'Enter a valid date.'),
  notes:z.string().trim().max(1000),
});
export type ExpenseForm=z.infer<typeof expenseFormSchema>;
export const voidReasonSchema=z.string().trim().min(1,'Enter a reason.').max(500);
