import { useEffect, useMemo, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useBlocker } from 'react-router';
import { ArrowDown, ArrowUp, FileArrowUp, Plus, X } from '@phosphor-icons/react';
import { Button, Field, TextArea } from '../../components/ui/controls';
import { PageHeading } from '../../components/layout/AppShell';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { ApiFailure, errorMessage } from '../auth/api';
import { pageSchema, productSchema, queryString, request, useBusinessMutation } from '../business/api';
import { occasions, guidePageSchema, guideSchema, type Guide, type Scent, validateGuide, weatherLabels } from './model';
import { ScentCard, ScentPresentation } from './presentation';
import { GuideImport } from './GuideImport';
import '../../styles/scents.css';

type Draft = Pick<Guide, 'productId'|'slug'|'shortDescription'|'description'|'scentProfile'|'weatherRating'|'mainNotes'|'bestFor'|'relatedIds'|'isFeatured'|'sortOrder'> & { version: number | null };
const blank: Draft = { productId:'', slug:'', shortDescription:'', description:'', scentProfile:'', weatherRating:null,
  mainNotes:[], bestFor:[], relatedIds:[], isFeatured:false, sortOrder:0, version:null };
function draftFrom(g: Guide): Draft {
  return { productId:g.productId, slug:g.slug, shortDescription:g.shortDescription, description:g.description,
    scentProfile:g.scentProfile, weatherRating:g.weatherRating, mainNotes:g.mainNotes, bestFor:g.bestFor,
    relatedIds:g.relatedIds, isFeatured:g.isFeatured, sortOrder:g.sortOrder, version:g.version };
}
function move<T>(list: T[], i: number, delta: number): T[] {
  const next = [...list]; const j = i + delta;
  if (j < 0 || j >= next.length) return next;
  [next[i], next[j]] = [next[j], next[i]]; return next;
}
function useGuideActions() {
  const mutation = useBusinessMutation();
  const client = useQueryClient();
  async function send(path: string, method: string, body: unknown) {
    const result = await mutation.mutateAsync({ path, method, body });
    await Promise.all([client.invalidateQueries({ queryKey:['public-scents'] }), client.invalidateQueries({ queryKey:['public-scent'] })]);
    return result;
  }
  return { send, pending:mutation.isPending };
}
function GuideEditor({ guide, onClose }: { guide?: Guide; onClose: () => void }) {
  const [record, setRecord] = useState(guide);
  const initial = useMemo(() => record ? draftFrom(record) : blank, [record]);
  const [draft, setDraft] = useState<Draft>(initial);
  const [errors, setErrors] = useState<Record<string,string>>({});
  const [failure, setFailure] = useState('');
  const [mode, setMode] = useState<'edit'|'preview'>('edit');
  const [previewKind, setPreviewKind] = useState<'detail'|'card'>('detail');
  const [relatedNames, setRelatedNames] = useState<Record<string,string>>(
    () => Object.fromEntries((guide?.relatedIds ?? []).map((id,i) => [id,guide?.relatedNames[i] ?? id])));
  const [productSearch, setProductSearch] = useState('');
  const [relatedSearch, setRelatedSearch] = useState('');
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);
  const actions = useGuideActions();
  const dirty = JSON.stringify(draft) !== JSON.stringify(initial) || !!note.trim();
  const blocker = useBlocker(dirty && !busy);
  const products = useQuery({ queryKey:['business','guide-products',productSearch],
    queryFn:({signal}) => request('/products' + queryString({ search:productSearch, status:'active', limit:50 }), pageSchema(productSchema), {signal}) });
  const selected = useQuery({ queryKey:['business','guide-product',draft.productId], enabled:!!draft.productId,
    queryFn:({signal}) => request('/products/' + draft.productId, productSchema, {signal}) });
  const related = useQuery({ queryKey:['business','guide-options',relatedSearch],
    queryFn:({signal}) => request('/scent-guides' + queryString({search:relatedSearch, limit:50}), guidePageSchema, {signal}) });
  function set<K extends keyof Draft>(key: K, value: Draft[K]) { setDraft(d => ({...d, [key]:value})); }
  function close() { if (!busy && (!dirty || window.confirm('Discard unsaved guide changes?'))) onClose(); }
  useEffect(() => {
    if (!dirty) return;
    const before = (event: BeforeUnloadEvent) => { event.preventDefault(); event.returnValue = ''; };
    window.addEventListener('beforeunload', before);
    return () => { window.removeEventListener('beforeunload', before); };
  }, [dirty]);
  useEffect(() => {
    if (blocker.state === 'blocked') {
      if (window.confirm('Leave with unsaved guide changes?')) blocker.proceed(); else blocker.reset();
    }
  }, [blocker]);
  function addNote() {
    if (!note.trim()) return;
    set('mainNotes', [...draft.mainNotes, note.trim()]); setNote('');
  }
  async function save(publish: boolean) {
    if (busy) return;
    const nextErrors = validateGuide(draft, publish || record?.status === 'published');
    if (!draft.productId) nextErrors.productId = 'Select a product.';
    if (Object.keys(nextErrors).length) { setErrors(nextErrors); setMode('edit'); return; }
    setErrors({}); setFailure(''); setBusy(true);
    try {
      const saved = guideSchema.parse(await actions.send(record ? '/scent-guides/' + record.id : '/scent-guides', record ? 'PATCH' : 'POST', draft));
      setRecord(saved);
      setDraft(draftFrom(saved));
      if (publish && saved.status === 'draft') {
        try { await actions.send('/scent-guides/' + saved.id + '/publish', 'POST', {version:saved.version}); }
        catch (e) { notify('warning', 'Draft saved', 'Publish can be retried from the guide list.'); throw e; }
      }
      notify('success', publish ? 'Guide published' : 'Guide saved'); onClose();
    } catch (e) { setFailure(errorMessage(e)); if (e instanceof ApiFailure) setErrors(e.fieldErrors); }
    finally { setBusy(false); }
  }
  const preview: Scent = {
    slug:draft.slug, name:selected.data?.name ?? 'Select a product', volumeMl:selected.data?.volumeMl ?? 0,
    sellingPrice:selected.data?.sellingPrice ?? '0.00', shortDescription:draft.shortDescription,
    description:draft.description, scentProfile:draft.scentProfile, mainNotes:draft.mainNotes, bestFor:draft.bestFor,
    weatherRating:draft.weatherRating ?? 0, isFeatured:draft.isFeatured, availability:selected.data && selected.data.stock > selected.data.reserved ? 'available' : 'out_of_stock',
    imageUrl:selected.data?.imageKey ? '/api/v1/products/' + selected.data.id + '/image' : null, inquiryUrl:null,
  };
  return <div className="guide-editor">
    <div className="guide-editor-heading"><div><h2>{record ? 'Edit scent guide' : 'Create scent guide'}</h2>
      {record?.status === 'published' && <p role="note">Saving updates the public page immediately.</p>}</div>
      <Button variant="outline" onClick={close} disabled={busy}>Close editor</Button></div>
    <div className="guide-mode"><Button variant={mode === 'edit' ? 'primary' : 'outline'} onClick={() => setMode('edit')}>Editor</Button>
      <Button variant={mode === 'preview' ? 'primary' : 'outline'} onClick={() => setMode('preview')}>Preview</Button></div>
    <div className={'guide-editor-grid mode-' + mode}>
      <div className="guide-fields">
        {!record && <><Field label="Search products" value={productSearch} onChange={e => setProductSearch(e.target.value)} />
          <label className="guide-label">Product<select value={draft.productId} onChange={e => {
            const p = products.data?.items.find(x => x.id === e.target.value);
            setDraft(d => ({...d, productId:e.target.value, slug:d.slug || (p?.name.toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'') ?? '')}));
          }}><option value="">Select an active product</option>{products.data?.items.map(p => <option key={p.id} value={p.id}>{p.name} · {p.volumeMl} mL</option>)}</select></label>
          {products.isError && <p role="alert">Unable to load products.</p>}</>}
        {record && <p className="muted">Product · {record.productName} · {record.volumeMl} mL</p>}
        {selected.data?.imageKey && <img className="guide-product-thumb" src={'/api/v1/products/' + selected.data.id + '/image'} alt={selected.data.name} />}
        <Field label="Public slug" value={draft.slug} onChange={e => set('slug',e.target.value)} error={errors.slug} />
        <Field label="Short description" value={draft.shortDescription} maxLength={240} onChange={e => set('shortDescription',e.target.value)} error={errors.shortDescription} />
        <TextArea label="Full description" value={draft.description} maxLength={5000} onChange={e => set('description',e.target.value)} />
        {errors.description && <p className="field-error">{errors.description}</p>}
        <Field label="Scent Profile" value={draft.scentProfile} maxLength={160} onChange={e => set('scentProfile',e.target.value)} error={errors.scentProfile} />
        <fieldset><legend>Main Notes</legend><div className="guide-inline"><Field label="New note" value={note} maxLength={80} onChange={e => setNote(e.target.value)} />
          <Button variant="outline" onClick={addNote}><Plus size={18} /> Add</Button></div>
          <ol className="guide-order">{draft.mainNotes.map((n,i) => <li key={i}><input aria-label={'Note ' + (i+1)} value={n} onChange={e => set('mainNotes',draft.mainNotes.map((v,j) => i === j ? e.target.value : v))} />
            <button aria-label="Move note up" disabled={!i} onClick={() => set('mainNotes',move(draft.mainNotes,i,-1))}><ArrowUp /></button>
            <button aria-label="Move note down" disabled={i === draft.mainNotes.length-1} onClick={() => set('mainNotes',move(draft.mainNotes,i,1))}><ArrowDown /></button>
            <button aria-label="Remove note" onClick={() => set('mainNotes',draft.mainNotes.filter((_,j) => i !== j))}><X /></button></li>)}</ol>
          {errors.mainNotes && <p className="field-error">{errors.mainNotes}</p>}</fieldset>
        <fieldset><legend>Best For</legend>{occasions.map(([v,l]) => <label className="guide-check" key={v}><input type="checkbox" checked={draft.bestFor.includes(v)}
          onChange={e => set('bestFor',e.target.checked ? [...draft.bestFor,v] : draft.bestFor.filter(x => x !== v))} /> {l}</label>)}
          {errors.bestFor && <p className="field-error">{errors.bestFor}</p>}</fieldset>
        <fieldset><legend>Weather Meter</legend><div className="guide-weather">{weatherLabels.map((l,i) => <label key={l}>
          <input type="radio" name="weather" checked={draft.weatherRating === i+1} onChange={() => set('weatherRating',i+1)} /> {l}</label>)}</div>
          {errors.weatherRating && <p className="field-error">{errors.weatherRating}</p>}</fieldset>
        <fieldset><legend>Similar Scents</legend><Field label="Search guides" value={relatedSearch} onChange={e => setRelatedSearch(e.target.value)} />
          <select aria-label="Add similar scent" value="" onChange={e => {
            const id = e.target.value;
            const option = related.data?.items.find(g => g.id === id);
            if (option) {
              setRelatedNames(names => ({...names,[id]:option.productName}));
              set('relatedIds',[...draft.relatedIds,id]);
            }
          }}>
            <option value="">Add a guide</option>{related.data?.items.filter(g => g.id !== record?.id && !draft.relatedIds.includes(g.id)).map(g => <option key={g.id} value={g.id}>{g.productName}</option>)}</select>
          <ol className="guide-order">{draft.relatedIds.map((id,i) => <li key={id}><span>{relatedNames[id] ?? id}</span>
            <button aria-label="Move similar scent up" disabled={!i} onClick={() => set('relatedIds',move(draft.relatedIds,i,-1))}><ArrowUp /></button>
            <button aria-label="Move similar scent down" disabled={i === draft.relatedIds.length-1} onClick={() => set('relatedIds',move(draft.relatedIds,i,1))}><ArrowDown /></button>
            <button aria-label="Remove similar scent" onClick={() => set('relatedIds',draft.relatedIds.filter(x => x !== id))}><X /></button></li>)}</ol>
        </fieldset>
        <label className="guide-check"><input type="checkbox" checked={draft.isFeatured} onChange={e => set('isFeatured',e.target.checked)} /> Featured scent</label>
        <Field label="Display order" type="number" min={0} max={100000} value={draft.sortOrder} onChange={e => set('sortOrder',Number(e.target.value))} />
        {errors.productId && <p className="field-error">{errors.productId}</p>}
      </div>
      <aside className="guide-preview"><p className="public-eyebrow">Live preview</p>
        <div className="guide-inline"><Button variant={previewKind === 'detail' ? 'primary' : 'outline'} onClick={() => setPreviewKind('detail')}>Detail</Button>
          <Button variant={previewKind === 'card' ? 'primary' : 'outline'} onClick={() => setPreviewKind('card')}>Card</Button></div>
        {previewKind === 'card' ? <ScentCard scent={preview} preview /> : <><ScentPresentation scent={preview} preview />
          <p className="scent-description">{draft.description}</p></>}</aside>
    </div>
    {failure && <p className="field-error" role="alert">{failure}</p>}
    <div className="guide-editor-actions"><Button variant="outline" onClick={() => { void save(false); }} disabled={busy}>
      {record?.status === 'published' ? 'Save public changes' : 'Save draft'}</Button>
      {record?.status !== 'published' && <Button state={busy ? 'loading' : undefined} onClick={() => { void save(true); }}>Publish</Button>}</div>
  </div>;
}

export function GuideManager() {
  const [editing,setEditing] = useState<Guide | 'new' | null>(null);
  const [importing,setImporting] = useState(false);
  const [deleting,setDeleting] = useState<Guide | null>(null);
  const [search,setSearch] = useState(''), [status,setStatus] = useState(''), [bestFor,setBestFor] = useState(''), [page,setPage] = useState(1);
  const actions = useGuideActions();
  const guides = useQuery({ queryKey:['business','scent-guides',search,status,bestFor,page],
    queryFn:({signal}) => request('/scent-guides' + queryString({search,status,bestFor,page}), guidePageSchema, {signal}) });
  async function act(g: Guide, action: 'publish'|'unpublish'|'delete') {
    try {
      await actions.send('/scent-guides/' + g.id + (action === 'delete' ? '' : '/' + action), action === 'delete' ? 'DELETE' : 'POST', {version:g.version});
      notify('success', action === 'delete' ? 'Guide deleted' : action === 'publish' ? 'Guide published' : 'Guide unpublished');
      setDeleting(null);
    } catch (e) { notify('error',errorMessage(e),e instanceof ApiFailure ? Object.values(e.fieldErrors).join(' ') : undefined); }
  }
  if (importing) return <GuideImport onClose={() => setImporting(false)} />;
  if (editing) return <GuideEditor key={editing === 'new' ? 'new' : editing.id} guide={editing === 'new' ? undefined : editing} onClose={() => setEditing(null)} />;
  return <>
    <PageHeading title="Scent Guides" description="Manage the public fragrance collection." />
    <div className="guide-editor-actions"><Button variant="outline" onClick={() => setImporting(true)}><FileArrowUp size={18} /> Import JSON</Button>
      <Button onClick={() => setEditing('new')}><Plus size={18} /> Create Guide</Button></div>
    <div className="guide-counts">{(['published','draft','featured'] as const).map(k => <div key={k}><span>{k}</span><strong>{guides.data?.counts[k] ?? '—'}</strong></div>)}</div>
    <div className="catalog-filters">
      <label>Search<input value={search} onChange={e => { setSearch(e.target.value); setPage(1); }} /></label>
      <label>Status<select value={status} onChange={e => { setStatus(e.target.value); setPage(1); }}><option value="">All</option><option value="draft">Draft</option><option value="published">Published</option></select></label>
      <label>Best For<select value={bestFor} onChange={e => { setBestFor(e.target.value); setPage(1); }}><option value="">All</option>
        {occasions.map(([v,l]) => <option key={v} value={v}>{l}</option>)}</select></label>
    </div>
    {guides.isPending ? <p role="status">Loading guides…</p> : guides.isError ? <p role="alert">Unable to load guides. <button onClick={() => { void guides.refetch(); }}>Retry</button></p>
      : !guides.data.items.length ? <p>No guides found.</p> : <div className="guide-list">{guides.data.items.map(g => <article key={g.id}>
        {g.hasImage && <img src={'/api/v1/products/' + g.productId + '/image'} alt="" />}
        <div><h3>{g.productName}</h3><p>{g.status} · {g.bestFor.map(v => occasions.find(([k]) => k === v)?.[1] ?? v).join(', ') || 'No occasions'}</p>
          <p>{g.weatherRating ? weatherLabels[g.weatherRating-1] : 'No weather rating'}{g.isFeatured ? ' · Featured' : ''}</p></div>
        <div className="guide-list-actions"><Button variant="outline" onClick={() => setEditing(g)}>Edit / Preview</Button>
          <Button variant="outline" disabled={actions.pending} onClick={() => { void act(g,g.status === 'draft' ? 'publish' : 'unpublish'); }}>{g.status === 'draft' ? 'Publish' : 'Unpublish'}</Button>
          <Button variant="destructive" onClick={() => setDeleting(g)}>Delete Guide</Button></div></article>)}</div>}
    <div className="catalog-pagination"><button disabled={page <= 1} onClick={() => setPage(page-1)}>Previous</button><span>Page {page}</span>
      <button disabled={!guides.data || page*20 >= guides.data.total} onClick={() => setPage(page+1)}>Next</button></div>
    {deleting && <PrecisionDialog open destructive title="Delete scent guide?" description={'Delete ' + deleting.productName + ' guide? The inventory product will remain.'}
      onOpenChange={v => { if (!v && !actions.pending) setDeleting(null); }} actions={<>
        <Button variant="outline" onClick={() => setDeleting(null)}>Cancel</Button>
        <Button variant="destructive" state={actions.pending ? 'loading' : undefined} onClick={() => { void act(deleting,'delete'); }}>Delete Guide</Button></>} />}
  </>;
}
