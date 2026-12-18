import { z } from 'zod';

export const currency = z.string().regex(/^\d{1,10}(\.\d{1,2})?$/, 'Enter a valid amount with up to two decimals.')
  .refine(v => Number(v) <= 1_000_000_000, 'Amount is too large.');
export const formSchema = z.object({
  name: z.string().trim().min(1, 'Enter a product name.').max(160),
  volume: z.string().regex(/^\d+$/).refine(v => Number(v) > 0 && Number(v) <= 100000, 'Enter a positive volume.'),
  price: currency.refine(v => Number(v) > 0, 'Price must be positive.'),
  stock: z.string().regex(/^\d+$/).refine(v => Number(v) <= 100000000, 'Stock is too large.'),
  cost: z.union([currency, z.literal('')]),
  threshold: z.string().regex(/^\d+$/).refine(v => Number(v) <= 100000000, 'Threshold is too large.'),
}).refine(v => Number(v.stock) === 0 || v.cost !== '', { path: ['cost'], message: 'Enter the unit purchase cost.' });
export type ProductFormValues = z.infer<typeof formSchema>;
