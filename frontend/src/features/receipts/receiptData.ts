import { z } from 'zod';

const decimal = z.string().regex(/^-?\d+(?:\.\d+)?$/);
export const receiptSchema = z.object({
  display: z.object({
    businessName: z.string(), contactNumber: z.string().nullable(),
    contactEmail: z.string().nullable(), address: z.string().nullable(),
    footer: z.string().nullable(), legacy: z.boolean(),
  }),
  reference: z.string(), saleReference: z.string(), status: z.enum(['completed', 'voided']),
  completedAt: z.string(), items: z.array(z.object({
    name: z.string(), volumeMl: z.number(), quantity: z.number(),
    unitPrice: decimal, subtotal: decimal,
  })),
  subtotal: decimal, discount: decimal, total: decimal,
  paymentMethod: z.string(), amountReceived: decimal.nullable(),
  changeAmount: decimal.nullable(), paymentReference: z.string().nullable(),
});
export type Receipt = z.infer<typeof receiptSchema>;

// Receipt amounts are already rounded and stored as decimal strings.
export function receiptMoney(value: string): string {
  const [whole, fraction = ''] = value.split('.');
  return '₱' + whole + '.' + fraction.padEnd(2, '0');
}

export function receiptDate(value: string) {
  const date = new Date(value);
  return {
    date: new Intl.DateTimeFormat('en-US', { timeZone: 'Asia/Manila', month: 'short', day: '2-digit', year: 'numeric' }).format(date),
    time: new Intl.DateTimeFormat('en-US', { timeZone: 'Asia/Manila', hour: 'numeric', minute: '2-digit', hour12: true }).format(date),
  };
}

export function receiptPayment(method: string): string {
  return ({ cash: 'Cash', gcash: 'GCash', bank: 'Bank transfer' } as Record<string, string>)[method] ?? method;
}

export function receiptFilename(reference: string, extension: 'pdf' | 'png', part?: number): string {
  const safe = reference.replace(/[^a-zA-Z0-9_-]/g, '_').slice(0, 80) || 'receipt';
  return 'hsi-receipt-' + safe + (part === undefined ? '' : '-part-' + part) + '.' + extension;
}
