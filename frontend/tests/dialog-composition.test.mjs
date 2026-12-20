import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { URL } from 'node:url';
import { runInThisContext } from 'node:vm';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import ts from 'typescript';

const require = createRequire(import.meta.url);
const { Dialog } = require('@base-ui/react/dialog');
const h = React.createElement;

// Server rendering cannot mount a DOM portal. Supply its context and render its
// children inline so the real Base UI backdrop and popup can be inspected.
const { DialogPortalContext } = require(join(dirname(require.resolve('@base-ui/react/dialog')), 'portal/DialogPortalContext.js'));
const testDialog = { ...Dialog, Portal: ({ children }) => h(DialogPortalContext.Provider, { value: false }, children) };

function loadSource(url, imports) {
  const source = readFileSync(url, 'utf8');
  const { outputText } = ts.transpileModule(source, { compilerOptions: {
    module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022,
  } });
  const module = { exports: {} };
  const execute = runInThisContext(`(function(require, module, exports) { ${outputText}\n})`);
  execute(name => Object.hasOwn(imports, name) ? imports[name] : require(name), module, module.exports);
  return module.exports;
}

const context = loadSource(new URL('../src/components/ui/modalContext.ts', import.meta.url), {});
const { PrecisionDialog } = loadSource(new URL('../src/components/ui/overlays.tsx', import.meta.url), {
  '@base-ui/react/dialog': { Dialog: testDialog }, './modalContext': context,
  '@phosphor-icons/react': { X: () => null }, sonner: {},
});

test('shared dialog renders one backdrop inside the closed navigation dialog root', () => {
  const html = renderToStaticMarkup(h(Dialog.Root, { open: false },
    h(PrecisionDialog, { open: true, title: 'Add product', description: 'Manage product information and its image.' })));
  assert.equal((html.match(/class="modal-backdrop"/g) ?? []).length, 1);
  assert.match(html, /class="dialog-popup"/);
  assert.match(html, /role="dialog"/);
  assert.match(html, /Add product/);
  assert.ok(html.indexOf('modal-backdrop') < html.indexOf('dialog-popup'));
});

test('Base UI suppresses an unforced backdrop in the same nested composition', () => {
  const html = renderToStaticMarkup(h(Dialog.Root, { open: false },
    h(Dialog.Root, { open: true }, h(Dialog.Backdrop, { className: 'modal-backdrop' }))));
  assert.doesNotMatch(html, /modal-backdrop/);
});
