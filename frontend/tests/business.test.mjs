import test from 'node:test';
import assert from 'node:assert/strict';
import { cents } from '../src/features/business/amounts.ts';
import { formSchema } from '../src/features/products/validation.ts';
import { stockStatus } from '../src/features/products/stockStatus.ts';

test('currency parsing uses integer cents and rejects invalid precision', () => {
  assert.equal(cents('12.34'), 1234);
  assert.equal(cents('12.3'), 1230);
  for (const value of ['-1', '1.234', '', 'NaN', '1.']) assert.equal(cents(value), null);
});
test('stock status uses sellable units and archive takes precedence', () => {
  for (const [stock, reserved, archivedAt, expected] of [
    [0, 0, null, 'Out of stock'], [1, 0, null, 'Available'], [2, 0, null, 'Available'],
    [2, 1, null, 'Available'], [2, 2, null, 'Out of stock'],
    [0, 0, '2026-12-18', 'Archived'], [2, 0, '2026-12-18', 'Archived'],
  ]) assert.equal(stockStatus({ stock, reserved, archivedAt }), expected);
});

test('product form requires cost for opening stock and valid prices', () => {
  const product = { name:'  Rose  ', volume:'50', price:'100', stock:'0', cost:'' };
  assert.equal(formSchema.parse(product).name, 'Rose');
  assert.equal(formSchema.safeParse({...product,stock:'1'}).success, false);
  assert.equal(formSchema.safeParse({...product,stock:'1',cost:'20'}).success, true);
  assert.equal(formSchema.safeParse({...product,price:'0'}).success, false);
});
