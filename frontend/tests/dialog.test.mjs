import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { URL } from 'node:url';

const theme = readFileSync(new URL('../src/styles/theme.css', import.meta.url), 'utf8');
const controls = readFileSync(new URL('../src/styles/controls.css', import.meta.url), 'utf8');

test('modal backdrop has separate dark and light tokens', () => {
  assert.match(theme, /--modal-backdrop:\s*rgb\(0 0 0 \/ \.55\)/);
  assert.match(theme, /--modal-backdrop:\s*rgb\(17 24 39 \/ \.30\)/);
  assert.match(controls, /\.modal-backdrop\s*\{[^}]*position: fixed;[^}]*inset: 0;[^}]*backdrop-filter: blur\(3px\)/);
  assert.doesNotMatch(controls.match(/\.dialog-popup\s*\{[^}]*\}/)?.[0] ?? '', /filter:/);
});

test('modal transitions have distinct timings and a reduced-motion fallback', () => {
  for (const token of ['--t-modal-backdrop: 180ms', '--t-modal-enter: 240ms', '--t-modal-exit: 160ms']) {
    assert.ok(theme.includes(token));
  }
  assert.match(controls, /\.dialog-popup\[data-ending-style\]\s*\{ transition-duration: var\(--t-modal-exit\)/);
  assert.match(controls, /@media \(prefers-reduced-motion: reduce\)\s*\{\s*\.modal-backdrop, \.dialog-popup\s*\{ transition: none/);
});
