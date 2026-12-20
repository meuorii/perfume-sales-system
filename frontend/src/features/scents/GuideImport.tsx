import { useRef, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { CheckCircle, Copy, FileArrowUp } from '@phosphor-icons/react';
import { Button, Field, TextArea } from '../../components/ui/controls';
import { PageHeading } from '../../components/layout/AppShell';
import { ApiFailure, errorMessage } from '../auth/api';
import { sessionKey, useSession } from '../auth/queries';
import { pageSchema, productSchema, queryString, request } from '../business/api';
import { occasionLabel, weatherLabels } from './model';
import { importPreviewSchema, importResultSchema, importFailure, importAttempt, parseImport, readySelection, toggleSelection,
  type ImportItem, type ImportPreview, type ImportPreviewRequest, type ImportCommitRequest, type ImportResult } from './importModel';
import template from './data/hsi-scent-guide-template.json';

function ProductPicker({ item, value, disabled, onSelect }: { item:ImportItem; value?:string; disabled:boolean; onSelect:(id:string) => void }) {
  const [open,setOpen] = useState(false);
  const [search,setSearch] = useState('');
  const products = useQuery({ queryKey:['business','import-products',search], enabled:open && search.trim().length >= 2,
    queryFn:({signal}) => request('/products' + queryString({search,status:'active',limit:50}),pageSchema(productSchema),{signal}) });
  const options = new Map(item.candidates.map(p => [p.id, {id:p.id,name:p.name,volumeMl:p.volumeMl,sellingPrice:p.sellingPrice}]));
  for (const p of products.data?.items ?? []) options.set(p.id,p);
  if (item.matchedProduct) options.set(item.matchedProduct.id,item.matchedProduct);
  return <details onToggle={e => setOpen(e.currentTarget.open)}>
    <summary>Choose an inventory product</summary>
    <Field label="Search active products" value={search} disabled={disabled} onChange={e => setSearch(e.target.value)} />
    {products.isFetching && <p role="status">Searching products…</p>}
    {products.isError && <p role="alert">Unable to search products.</p>}
    <label className="guide-label">Inventory product
      <select disabled={disabled} value={value ?? item.matchedProduct?.id ?? ''} onChange={e => { if (e.target.value) onSelect(e.target.value); }}>
        <option value="">Select a product</option>
        {[...options.values()].map(p => <option key={p.id} value={p.id}>{p.name} · {p.volumeMl} mL · ₱{p.sellingPrice}</option>)}
      </select>
    </label>
  </details>;
}

export function GuideImport({ onClose }: { onClose:() => void }) {
  const session = useSession();
  const client = useQueryClient();
  const [text,setText] = useState('');
  const [step,setStep] = useState<'input'|'preview'|'result'>('input');
  const [preview,setPreview] = useState<ImportPreview | null>(null);
  const [result,setResult] = useState<ImportResult | null>(null);
  const [mappings,setMappings] = useState<Record<string,string>>({});
  const [selected,setSelected] = useState<number[]>([]);
  const [stale,setStale] = useState(false);
  const [message,setMessage] = useState('');
  const attempt = useRef<{signature:string; key:string} | null>(null);
  const committing = useRef(false);
  const [conflicted,setConflicted] = useState(false);
  const [reference,setReference] = useState('');
  const file = useRef<HTMLInputElement>(null);
  function edit(value:string) {
    setText(value); setPreview(null); setResult(null); setMappings({}); setSelected([]); setStale(false); setMessage(''); setConflicted(false); setReference(''); attempt.current = null;
  }
  async function post<T>(path:string, body:unknown, schema:Parameters<typeof request<T>>[1]):Promise<T> {
    if (!session.data) throw new Error('Sign in again before importing.');
    return request(path,schema,{method:'POST',headers:{'Content-Type':'application/json','X-CSRF-Token':session.data.csrfToken},body:JSON.stringify(body)});
  }
  const previewMutation = useMutation({ mutationFn:(body:ImportPreviewRequest) => post('/scent-guides/import/preview',body,importPreviewSchema) });
  const commitMutation = useMutation({ mutationFn:(body:ImportCommitRequest) => post('/scent-guides/import/commit',body,importResultSchema) });
  const busy = previewMutation.isPending || commitMutation.isPending;
  async function runPreview() {
    const parsed = parseImport(text);
    if ('error' in parsed) { setMessage(parsed.error); return; }
    setMessage('');
    try {
      const data = await previewMutation.mutateAsync({document:parsed.document,mappings});
      const ready = readySelection(data);
      setSelected(preview ? ready.filter(i => selected.includes(i) || preview.items[i]?.status !== 'ready') : ready);
      setPreview(data); setStale(false); setConflicted(false); setReference(''); setStep('preview');
    } catch (e) { setMessage(errorMessage(e)); }
  }
  async function commit() {
    const parsed = parseImport(text);
    if ('error' in parsed || !preview || stale || conflicted || !selected.length || committing.current) return;
    const resolved = {...mappings};
    for (const item of preview.items) if (item.matchedProduct) resolved[item.index] = item.matchedProduct.id;
    const payload = {document:parsed.document,mappings:resolved,selected};
    attempt.current = importAttempt(attempt.current, JSON.stringify(payload), () => crypto.randomUUID());
    committing.current = true;
    setMessage(''); setReference('');
    try {
      const data = await commitMutation.mutateAsync({...payload,key:attempt.current.key});
      setResult(data); setStep('result');
      await Promise.all([
        client.invalidateQueries({queryKey:['business','scent-guides']}),
        client.invalidateQueries({queryKey:['business','guide-options']}),
        client.invalidateQueries({queryKey:['business','guide-products']}),
      ]);
    } catch (e) {
      if (e instanceof ApiFailure) {
        const failure = importFailure(e.status,e.code);
        setMessage(failure.message); setConflicted(failure.revalidate); setReference(e.requestId ?? '');
        if (failure.refreshSession) void client.invalidateQueries({queryKey:sessionKey});
        if (Object.keys(e.fieldErrors).length) setMessage(failure.message + ' ' + Object.values(e.fieldErrors).join(' '));
      } else setMessage(errorMessage(e) + ' Your preview has been preserved.');
    } finally { committing.current = false; }
  }
  function close() {
    if (!busy && (step === 'result' || !text || window.confirm('Close import and discard the current workspace?'))) onClose();
  }
  async function copy() {
    try { await navigator.clipboard.writeText(text); setMessage('JSON copied.'); }
    catch { setMessage('Clipboard unavailable. Select and copy the JSON text manually.'); }
  }
  return <>
    <PageHeading title="Import JSON" description="Review inventory matches and create scent guides as drafts." />
    <div className="import-workspace">
      {step === 'input' && <>
        <div className="guide-editor-actions">
          <Button onClick={() => edit(JSON.stringify(template,null,2))} disabled={busy}>Load HSI Template</Button>
          <Button variant="outline" disabled={!text || busy} onClick={() => { void copy(); }}><Copy size={18} /> Copy JSON</Button>
          <Button variant="outline" disabled={!text || busy} onClick={() => edit('')}>Clear</Button>
          <Button variant="outline" disabled={busy} onClick={() => file.current?.click()}><FileArrowUp size={18} /> Open JSON file</Button>
          <input ref={file} type="file" accept=".json,application/json" hidden onChange={e => {
            const f = e.target.files?.[0]; e.target.value = '';
            if (!f) return;
            if (f.size > 1024 * 1024) { setMessage('Choose a JSON file smaller than 1 MB.'); return; }
            void f.text().then(edit).catch(() => setMessage('Unable to read the file.'));
          }} />
        </div>
        <TextArea label="Import JSON document" className="import-json" rows={18} value={text} disabled={busy}
          onChange={e => edit(e.target.value)} />
        <div className="guide-editor-actions"><Button state={previewMutation.isPending ? 'loading' : undefined}
          disabled={!text || busy} onClick={() => { void runPreview(); }}>Preview Import</Button>
          <Button variant="outline" disabled={busy} onClick={close}>Close</Button></div>
      </>}
      {step === 'preview' && preview && <>
        <div className="import-summary" role="status">
          <span>Total {preview.summary.total}</span><span>Ready {preview.summary.ready}</span>
          <span>Existing {preview.summary.existing}</span>
          <span>Needs attention {preview.summary.unmatched + preview.summary.invalid + preview.summary.conflicts}</span>
        </div>
        {stale && <p role="status">Product matches changed. Revalidate before importing.</p>}
        <div className="import-items">{preview.items.map(item => <article key={item.index} className="import-item">
          <div className="import-item-heading">
            <label><input type="checkbox" checked={selected.includes(item.index)} disabled={item.status !== 'ready' || stale || busy}
              onChange={() => { setSelected(s => toggleSelection(s,item.index)); }} /> {item.guide.productName}</label>
            <span className="import-status">{item.status.replaceAll('_',' ')}</span>
          </div>
          <p>{item.matchedProduct ? item.matchedProduct.name + ' · ' + item.matchedProduct.volumeMl + ' mL' : 'No matched product'} · /{item.guide.slug}</p>
          <p>{item.guide.mainNotes.join(' · ')} · {item.guide.scentProfile}</p>
          <p>{item.guide.bestFor.map(occasionLabel).join(' · ')} · {weatherLabels[item.guide.weatherRating-1] ?? 'Invalid rating'}
            {item.guide.isFeatured ? ' · Featured' : ''}</p>
          {item.messages.map((m,i) => <p key={i} className="field-error">{m}{item.existingSlug ? ' /' + item.existingSlug : ''}</p>)}
          <details><summary>Descriptions and similar scents</summary><p>{item.guide.shortDescription}</p>
            <p>{item.guide.description}</p><p>Similar scents · {item.guide.relatedSlugs.join(', ') || 'None'}</p>
            {item.warnings.map((w,i) => <p key={i} className="field-error">{w}</p>)}</details>
          <ProductPicker item={item} value={mappings[item.index]} disabled={busy} onSelect={id => { setMappings(m => ({...m,[item.index]:id})); setStale(true); }} />
        </article>)}</div>
        <div className="guide-editor-actions">
          {(stale || message || conflicted) && <Button disabled={busy} state={previewMutation.isPending ? 'loading' : undefined} onClick={() => { void runPreview(); }}>Revalidate</Button>}
          <Button state={commitMutation.isPending ? 'loading' : undefined} disabled={busy || stale || conflicted || !selected.length}
            onClick={() => { void commit(); }}>{commitMutation.isPending ? 'Importing ' + selected.length + ' guides…' : 'Import ' + selected.length + ' Guides'}</Button>
          <Button variant="outline" disabled={busy} onClick={() => { setStep('input'); setMessage(''); }}>Edit JSON</Button>
          <Button variant="outline" disabled={busy} onClick={close}>Close</Button>
        </div>
        {commitMutation.isPending && <p role="status">Importing {selected.length} guides…</p>}
      </>}
      {step === 'result' && result && <>
        <h2><CheckCircle size={22} /> {result.alreadyProcessed ? 'Import already processed' : 'Import complete'}</h2>
        <p role="status">{result.alreadyProcessed ? 'The earlier request was processed. No additional guides were created.' : result.created.length + ' created as drafts · ' + result.skipped.length + ' skipped'}</p>
        {result.warnings.map((w,i) => <p key={i}>{w}</p>)}
        <div className="guide-editor-actions"><Button onClick={onClose}>View Guides</Button>
          <Button variant="outline" onClick={onClose}>Close Import</Button></div>
      </>}
      {message && <p role="status" className="field-error">{message}{reference && ' Reference ' + reference + '.'}</p>}
    </div>
  </>;
}
