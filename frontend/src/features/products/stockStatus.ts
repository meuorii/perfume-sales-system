export function stockStatus(product: { stock: number; reserved: number; archivedAt: string | null }): 'Available' | 'Out of stock' | 'Archived' {
  if (product.archivedAt) return 'Archived';
  return product.stock - product.reserved > 0 ? 'Available' : 'Out of stock';
}
