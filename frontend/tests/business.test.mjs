import test from 'node:test';
import assert from 'node:assert/strict';
import { cents } from '../src/features/business/amounts.ts';
import { formSchema } from '../src/features/products/validation.ts';
import { stockStatus } from '../src/features/products/stockStatus.ts';
import { presetPeriod, validPeriod } from '../src/features/insights/period.ts';
import { expenseFormSchema, voidReasonSchema } from '../src/features/insights/expenseValidation.ts';
import { businessForm, receiptForm, passwordForm } from '../src/features/insights/settingsValidation.ts';
import { queryPresentation, shouldRevealContent, shouldDrawChart, entranceDelay } from '../src/components/motion/lifecycle.ts';
import { readThemePreference, saveThemePreference, resolveTheme, oppositeTheme } from '../src/app/themePreference.ts';

test('theme toggle resolves system and switches to the opposite explicit theme', () => {
  assert.equal(resolveTheme('system', true), 'light');
  assert.equal(resolveTheme('system', false), 'dark');
  assert.equal(oppositeTheme(resolveTheme('system', true)), 'dark');
  assert.equal(oppositeTheme(resolveTheme('system', false)), 'light');
  assert.equal(oppositeTheme('light'), 'dark');
});

test('theme preferences persist and tolerate unavailable storage', () => {
  const values = new Map();
  const storage = {getItem: key => values.get(key) ?? null, setItem: (key, value) => values.set(key, value)};
  assert.equal(readThemePreference(storage), 'dark');
  saveThemePreference(storage, 'system');
  assert.equal(readThemePreference(storage), 'system');
  saveThemePreference(storage, 'light');
  assert.equal(readThemePreference(storage), 'light');
  const unavailable = {getItem() { throw Error(); }, setItem() { throw Error(); }};
  assert.equal(readThemePreference(unavailable), 'dark');
  assert.doesNotThrow(() => saveThemePreference(unavailable, 'dark'));
});

test('coordinated entrance offsets overlap and cap long lists', () => {
  assert.deepEqual(['heading','toolbar','chart','secondary','recent'].map(p=>entranceDelay(p)), [0,60,360,420,480]);
  assert.deepEqual([0,1,2,3,20].map(i=>entranceDelay('card',i)), [120,180,240,300,480]);
});

test('query presentation retains usable data on refresh and distinguishes previous filters', () => {
  const base = {data: undefined, isPending: true, isFetching: true, isError: false};
  assert.equal(queryPresentation(base).loading, true);
  const cached = {...base, data: [], isPending: false};
  assert.equal(queryPresentation(cached).loading, false);
  assert.equal(queryPresentation(cached).refreshing, true);
  assert.equal(queryPresentation({...cached, isError: true}).refreshFailed, true);
  assert.equal(queryPresentation({...cached, isPlaceholderData: true}).previous, true);
  assert.equal(queryPresentation({...base, isPending: false, isError: true}).failed, true);
});

test('content and chart entrances respect readiness and reduced motion', () => {
  assert.equal(shouldRevealContent(true, false, false, true), true);
  assert.equal(shouldRevealContent(false, false, false, true), false);
  assert.equal(shouldRevealContent(true, false, true, true), false);
  assert.equal(shouldRevealContent(true, false, false, false), false);
  assert.equal(shouldDrawChart(false, false, false), false);
  assert.equal(shouldDrawChart(true, false, false), true);
  assert.equal(shouldDrawChart(true, true, false), false);
  assert.equal(shouldDrawChart(true, false, true), false);
});

test('business, receipt and password settings validation', () => {
  const business={businessName:' HSI ',contactNumber:'',contactEmail:'owner@example.com',businessAddress:''};
  assert.equal(businessForm.parse(business).businessName,'HSI');
  assert.equal(businessForm.safeParse({...business,contactEmail:'invalid'}).success,false);
  assert.equal(receiptForm.safeParse({receiptName:'',receiptShowContacts:false,receiptFooter:'x'.repeat(501)}).success,false);
  const password={currentPassword:'current',newPassword:'a long new password',confirmation:'a long new password'};
  assert.equal(passwordForm.safeParse(password).success,true);
  assert.equal(passwordForm.safeParse({...password,confirmation:'different'}).success,false);
});

test('calendar presets and inclusive date validation', () => {
  assert.deepEqual(presetPeriod('month','2024-02-15'),{from:'2024-02-01',to:'2024-02-29'});
  assert.deepEqual(presetPeriod('week','2026-12-18'),{from:'2026-12-14',to:'2026-12-20'});
  assert.equal(validPeriod({from:'2026-02-30',to:'2026-03-01'}),false);
  assert.equal(validPeriod({from:'2026-12-18',to:'2026-12-17'}),false);
});

test('expense form and void reason validation', () => {
  const expense={description:' Packaging ',category:'packaging',amount:'12.34',expenseDate:'2026-12-18',notes:''};
  assert.equal(expenseFormSchema.parse(expense).description,'Packaging');
  for(const amount of ['0','-1','1.234','1000000001']) assert.equal(expenseFormSchema.safeParse({...expense,amount}).success,false);
  assert.equal(expenseFormSchema.safeParse({...expense,category:'shipping'}).success,false);
  assert.equal(voidReasonSchema.safeParse('  ').success,false);
  assert.equal(voidReasonSchema.parse(' Duplicate '),'Duplicate');
});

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
