import type { ColumnDef } from '@tanstack/react-table';
import type { ChartPoint } from '../../components/ui/charts';
import type { Status } from '../../components/ui/content';

// Illustrative values for the development preview only.
export const exampleUnitAmount = 125;
export const chartData: ChartPoint[] = [
  { label: 'Mon', primary: 18000, secondary: 12000 }, { label: 'Tue', primary: 24000, secondary: 17000 },
  { label: 'Wed', primary: 21000, secondary: 19000 }, { label: 'Thu', primary: 31000, secondary: 23000 },
  { label: 'Fri', primary: 28000, secondary: 22000 }, { label: 'Sat', primary: 36000, secondary: 26000 },
];
export const products = [
  { name: 'Example fragrance · 50 ml', volume: '50 ml', price: '₱850.00', cost: '₱420.00', margin: '₱430.00', stock: 24, status: 'Available' as Status },
  { name: 'Example fragrance · 30 ml', volume: '30 ml', price: '₱580.00', cost: '₱290.00', margin: '₱290.00', stock: 3, status: 'Available' as Status },
];
export type ExampleRow = { reference: string; description: string; status: Status; amount: number };
export const rows: ExampleRow[] = [
  { reference: 'DEMO-001', description: 'Sample entry A', status: 'Paid', amount: 850 },
  { reference: 'DEMO-002', description: 'Sample entry B', status: 'Pending', amount: 580 },
  { reference: 'DEMO-003', description: 'Sample entry C', status: 'Cancelled', amount: 1200 },
];
const numericMeta = { numeric: true };
export const columns: ColumnDef<ExampleRow, unknown>[] = [
  { accessorKey: 'reference', header: 'Reference' },
  { accessorKey: 'description', header: 'Description' },
  { accessorKey: 'status', header: 'Status' },
  { accessorKey: 'amount', header: 'Amount', meta: numericMeta },
];

