import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { URL } from 'node:url';
import { runInThisContext } from 'node:vm';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import ts from 'typescript';
import * as data from '../src/features/receipts/receiptData.ts';

const require = createRequire(import.meta.url);
const h = React.createElement;
function loadSource(name, imports) {
  const source = readFileSync(new URL('../src/features/receipts/' + name, import.meta.url), 'utf8');
  const { outputText } = ts.transpileModule(source, { compilerOptions: {
    module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, esModuleInterop: true, target: ts.ScriptTarget.ES2022,
  } });
  const module = { exports: {} };
  runInThisContext('(function(require, module, exports) {' + outputText + '\n})')(
    key => Object.hasOwn(imports, key) ? imports[key] : require(key), module, module.exports);
  return module.exports;
}
const { ReceiptPaper } = loadSource('ReceiptPaper.tsx', {
  './receipt-logo.png': { __esModule: true, default: '/receipt-logo.png' }, './receiptData': data,
});
const actions = loadSource('receiptActions.ts', { './receiptData': data });
let queryState = { isPending: true };
const { ReceiptDialog } = loadSource('ReceiptDialog.tsx', {
  '@tanstack/react-query': { useQuery: () => queryState },
  'motion/react': { useReducedMotion: () => true, motion: { div: ({ children }) => h('div', null, children) } },
  '@phosphor-icons/react': { FilePdf: () => null, Image: () => null, Printer: () => null },
  '../../components/ui/controls': { Button: ({ children, disabled }) => h('button', { disabled }, children) },
  '../../components/ui/overlays': { PrecisionDialog: ({ title, description, children, actions: footer }) =>
    h('div', { role: 'dialog', 'aria-label': title }, h('p', null, description), children, footer) },
  '../../components/motion/patterns': { ease: [], timing: { button: .18 } },
  '../business/api': { request: () => {} },
  './ReceiptPaper': { ReceiptPaper }, './receiptData': data, './receiptActions': actions,
});
const sample = {
  display: { businessName: 'HSI Motivational Perfumes', contactNumber: null, contactEmail: null, address: null, footer: null, legacy: false },
  reference: 'R-123', saleReference: 'S-123', status: 'voided', completedAt: '2026-12-18T07:09:00Z',
  items: [{ name: 'P SIXTY 7', volumeMl: 50, quantity: 2, unitPrice: '320.00', subtotal: '640.00' }],
  subtotal: '640.00', discount: '10.00', total: '630.00', paymentMethod: 'cash',
  amountReceived: '700.00', changeAmount: '70.00', paymentReference: null,
};

test('native receipt renders historical values, logo, void status and optional fields', () => {
  const receipt = data.receiptSchema.parse(sample);
  const html = renderToStaticMarkup(h(ReceiptPaper, { receipt }));
  for (const value of ['receipt-logo.png', 'HSI Motivational Perfumes', 'VOIDED', 'P SIXTY 7',
    '50 mL', '₱320.00', '₱630.00', '₱70.00', '3:09 PM', 'Thank you for your purchase!']) assert.ok(html.includes(value), value);
  assert.doesNotMatch(html, /Payment reference|<iframe/);
  const custom = renderToStaticMarkup(h(ReceiptPaper, { receipt: { ...receipt,
    display: { ...receipt.display, footer: 'Custom footer' }, paymentMethod: 'bank',
    paymentReference: 'BANK-123', amountReceived: null, changeAmount: null } }));
  assert.match(custom, /Custom footer/);
  assert.match(custom, /Bank transfer/);
  assert.match(custom, /BANK-123/);
  assert.doesNotMatch(custom, /Received|Change/);
});

test('editorial receipt keeps full references and scent details in responsive rows', () => {
  const reference = 'R-354BB7CCF33E4EE5904C6CFE5BF6020C';
  const saleReference = 'S-354BB7CCF33E4EE5904C6CFE5BF6020C';
  const html = renderToStaticMarkup(h(ReceiptPaper, { receipt: { ...sample, reference, saleReference } }));
  for (const value of [reference, saleReference, 'Scent Purchases', 'receipt-references',
    'receipt-scent', 'P SIXTY 7', '50 mL']) assert.ok(html.includes(value), value);
  const css = readFileSync(new URL('../src/styles/business.css', import.meta.url), 'utf8');
  assert.match(css, /\.receipt-paper\s*\{[^}]*width:min\(400px,100%\)/);
  assert.match(css, /\.receipt-references > div\s*\{[^}]*flex-wrap:wrap/);
});

test('export uses authenticated endpoints and validates the returned file and parts', async () => {
  const signal = new globalThis.AbortController().signal;
  const blob = {};
  const fetcher = async (url, options) => {
    assert.equal(url, '/api/v1/sales/id/receipt.png?part=2');
    assert.equal(options.credentials, 'same-origin');
    assert.equal(options.signal, signal);
    return { ok: true, headers: { get: key => key === 'Content-Type' ? 'image/png' : '3' }, blob: async () => blob };
  };
  assert.deepEqual(await actions.fetchReceiptFile('id', 'png', 2, signal, fetcher), { blob, parts: 3 });
  await assert.rejects(actions.fetchReceiptFile('id', 'pdf', 1, signal, async () => ({
    ok: true, headers: { get: () => 'text/html' },
  })), /unexpected file/);
  await assert.rejects(actions.fetchReceiptFile('id', 'pdf', 1, signal, async () => ({ ok: false, status: 401 })), /Sign in/);
  assert.equal(data.receiptFilename('../R 123', 'png', 2), 'hsi-receipt-___R_123-part-2.png');
  assert.equal(actions.receiptUrl('id', 'pdf'), '/api/v1/sales/id/receipt.pdf');
});

test('dialog announces loading and errors, and uses native content when ready', () => {
  const render = () => renderToStaticMarkup(h(ReceiptDialog, { sale: { id: 'id', receiptReference: 'R-123' }, close: () => {} }));
  queryState = { isPending: true };
  assert.match(render(), /role="status"/);
  queryState = { isPending: false, isError: true };
  assert.match(render(), /role="alert"/);
  queryState = { isPending: false, isError: false, data: sample };
  const html = render();
  for (const label of ['Download PDF', 'Download Image', 'Print', 'VOIDED', 'Open PDF']) assert.ok(html.includes(label));
  assert.doesNotMatch(html, /<iframe/);
});

test('printing validates the PDF and targets an isolated frame', async () => {
  const previous = { fetch: globalThis.fetch, document: globalThis.document, window: globalThis.window };
  let printed = false;
  let onAfterPrint;
  const frame = {
    isConnected: false, setAttribute() {}, remove() { this.isConnected = false; },
    contentWindow: { addEventListener(_event, callback) { onAfterPrint = callback; },
      focus() {}, print() { printed = true; onAfterPrint(); } },
  };
  try {
    globalThis.fetch = async (url, options) => {
      assert.equal(url, '/api/v1/sales/id/receipt.pdf');
      assert.equal(options.credentials, 'same-origin');
      return new globalThis.Response('PDF', { headers: { 'Content-Type': 'application/pdf' } });
    };
    globalThis.document = { createElement: () => frame };
    globalThis.window = { setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout };
    const host = { append(element) { assert.equal(element, frame); frame.isConnected = true; frame.onload(); } };
    await actions.printReceipt('id', new globalThis.AbortController().signal, host);
    assert.equal(printed, true);
    assert.match(frame.src, /^blob:/);
    assert.equal(frame.isConnected, false);
    globalThis.fetch = async () => new globalThis.Response('Unauthorized', { status: 401 });
    await assert.rejects(actions.printReceipt('id', new globalThis.AbortController().signal, host), /Sign in/);
  } finally {
    Object.assign(globalThis, previous);
  }
});
