import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { URL } from 'node:url';
import { parseImport, importPreviewSchema, importResultSchema, readySelection, toggleSelection, importFailure, importAttempt } from '../src/features/scents/importModel.ts';

const template = readFileSync(new URL('../src/features/scents/data/hsi-scent-guide-template.json',import.meta.url),'utf8');
test('bundled template and custom JSON parsing', () => {
  const parsed = parseImport(template);
  assert.ok('document' in parsed);
  assert.equal(parsed.document.guides.length,8);
  assert.equal(parsed.document.guides[1].productName,'Myself');
  assert.ok(parsed.document.guides.every(g => g.mainNotes.length === 3));
  assert.ok('error' in parseImport('{'));
  assert.ok('error' in parseImport('{"schemaVersion":2,"guides":[]}'));
  assert.ok('error' in parseImport('{"schemaVersion":1,"guides":[],"status":"published"}'));
});
test('preview statuses and selection exclude non-ready entries', () => {
  const doc = JSON.parse(template);
  const items = ['ready','existing','unmatched_product','ambiguous_product','invalid'].map((status,index) => ({
    index, status, guide:doc.guides[index], matchedProduct:null, candidates:[], existingSlug:null, messages:[], warnings:[],
  }));
  const preview = importPreviewSchema.parse({summary:{total:5,ready:1,existing:1,unmatched:2,invalid:1,conflicts:0},items});
  assert.deepEqual(readySelection(preview),[0]);
  assert.deepEqual(toggleSelection([0],0),[]);
  assert.deepEqual(toggleSelection([],0),[0]);
  assert.deepEqual(importResultSchema.parse({created:['y-edp'],skipped:[],warnings:[]}).created,['y-edp']);
});
test('availability and conflict preserve the reviewed request and retry key', () => {
  assert.equal(importFailure(503,'DATABASE_UNAVAILABLE').revalidate,false);
  assert.equal(importFailure(409,'CONFLICT').revalidate,true);
  assert.equal(importFailure(403,'CSRF_INVALID').refreshSession,true);
  assert.equal(importFailure(0,'NETWORK_ERROR').revalidate,false);
  let count = 0;
  const key = () => String(++count);
  const first = importAttempt(null,'reviewed payload',key);
  assert.equal(importAttempt(first,'reviewed payload',key).key,first.key);
  assert.notEqual(importAttempt(first,'changed selection',key).key,first.key);
  assert.equal(importResultSchema.parse({created:[],skipped:['y-edp'],warnings:[],alreadyProcessed:true}).alreadyProcessed,true);
});
