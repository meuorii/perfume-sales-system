import { DialogPresence } from '../../components/ui/DialogPresence';
import { useRef, useState } from 'react';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { queryPresentation } from '../../components/motion/lifecycle';
import { PageMotion, ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady } from '../../components/motion/pageMotion';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { Package, Stack, WarningCircle, Plus, ClockCounterClockwise, PencilSimple, Archive, ArrowUUpLeft, ArrowLineDown, SlidersHorizontal, Trash } from '@phosphor-icons/react';
import { Button, Field, PrecisionSelect, TextArea } from '../../components/ui/controls';
import { EmptyState, Pagination, ProductCard, StatisticsCard } from '../../components/ui/content';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { PageHeading } from '../../components/layout/AppShell';
import { ApiFailure, errorMessage } from '../auth/api';
import { money, pageSchema, productSchema, queryString, request, summarySchema, useBusinessMutation, useDebounced, type Product } from '../business/api';
import { StockHistory } from '../inventory/StockHistory';
import { currency, formSchema, type ProductFormValues } from './validation';
import { stockStatus } from './stockStatus';

function ProductForm({ product, close }: { product?: Product; close: () => void }) {
  const mutation = useBusinessMutation();
  const [key] = useState(() => crypto.randomUUID());
  const [saved, setSaved] = useState<Product | undefined>(product);
  const [file, setFile] = useState<File>();
  const [preview, setPreview] = useState<string>();
  const [remove, setRemove] = useState(false);
  const [failure, setFailure] = useState('');
  const input = useRef<HTMLInputElement>(null);
  const form = useForm<ProductFormValues>({ resolver: zodResolver(formSchema), defaultValues: {
    name: product?.name ?? '', volume: String(product?.volumeMl ?? 50), price: product?.sellingPrice ?? '',
    stock: '0', cost: '',
  } });
  function selectFile(next?: File) {
    if (preview) URL.revokeObjectURL(preview);
    setPreview(undefined); setFile(undefined);
    if (!next) return;
    if (!['image/jpeg','image/png','image/webp'].includes(next.type) || next.size > 5 * 1024 * 1024) {
      setFailure('Choose a JPEG, PNG or WebP image up to 5 MB.'); return;
    }
    setFailure(''); setFile(next); setPreview(URL.createObjectURL(next)); setRemove(false);
  }
  function finish() { if (preview) URL.revokeObjectURL(preview); close(); }
  const submit = form.handleSubmit(async values => {
    setFailure('');
    const data = { name: values.name, volumeMl: Number(values.volume), sellingPrice: values.price };
    let current = saved;
    try {
      const result = current
        ? await mutation.mutateAsync({ path: '/products/' + current.id, method: 'PATCH', body: { product: data, version: current.version } })
        : await mutation.mutateAsync({ path: '/products', body: { key, product: data, initialStock: Number(values.stock), unitCost: values.cost || null } });
      current = productSchema.parse(result); setSaved(current);
      if (file) await mutation.mutateAsync({ path: '/products/' + current.id + '/image', body: file });
      else if (remove && current.imageKey) await mutation.mutateAsync({ path: '/products/' + current.id + '/image', method: 'DELETE' });
      notify('success', product ? 'Product updated' : 'Product created'); finish();
    } catch (e) {
      if (e instanceof ApiFailure) {
        const fields: Record<string, keyof ProductFormValues> = { name:'name', volumeMl:'volume', sellingPrice:'price',
          initialStock:'stock', unitCost:'cost' };
        for (const [key,message] of Object.entries(e.fieldErrors)) {
          const field = fields[key];
          if (field) form.setError(field, { type:'server', message });
        }
      }
      setFailure((current && !product ? 'Product saved. ' : '') + errorMessage(e));
    }
  });
  return <PrecisionDialog open onOpenChange={open => { if (!open && !mutation.isPending) finish(); }}
    title={product ? 'Edit product' : 'Add product'} description="Manage product information and its image."
    actions={<><Button variant="outline" disabled={mutation.isPending} onClick={finish}>Cancel</Button>
      <Button state={mutation.isPending ? 'loading' : 'idle'} onClick={() => { void submit(); }}>Save product</Button></>}>
    <form className="business-form" onSubmit={submit}>
      <div className="image-editor">
        {(preview || (saved?.imageKey && !remove)) && <img src={preview || '/api/v1/products/' + saved?.id + '/image?v=' + saved?.version} alt="Product image preview" />}
        <div><label className="field-label" htmlFor="product-image">Product image</label>
          <input ref={input} id="product-image" type="file" accept="image/jpeg,image/png,image/webp" onChange={e => selectFile(e.target.files?.[0])} />
          <p className="help">JPEG, PNG or WebP, up to 5 MB.</p>
          {(file || saved?.imageKey) && !remove && <Button variant="ghost" size="compact" onClick={() => {
            selectFile(); setRemove(true); if (input.current) input.current.value = '';
          }}>Remove image</Button>}
        </div>
      </div>
      <Field label="Perfume name" {...form.register('name')} error={form.formState.errors.name?.message} />
      <div className="form-grid">
        <Field label="Volume (mL)" inputMode="numeric" {...form.register('volume')} error={form.formState.errors.volume?.message} />
        <Field label="Selling price (PHP)" inputMode="decimal" {...form.register('price')} error={form.formState.errors.price?.message} />
        {!product && !saved && <><Field label="Initial stock" inputMode="numeric" {...form.register('stock')} error={form.formState.errors.stock?.message} />
          <Field label="Unit purchase cost (PHP)" inputMode="decimal" {...form.register('cost')} error={form.formState.errors.cost?.message} /></>}
      </div>
      {failure && <p role="alert" className="field-error">{failure}</p>}
      <button type="submit" hidden />
    </form>
  </PrecisionDialog>;
}

function StockDialog({ product: p, mode, close }: { product: Product; mode: 'restock' | 'adjust'; close: () => void }) {
  const mutation = useBusinessMutation(); const key = useRef(crypto.randomUUID());
  const [quantity, setQuantity] = useState('1'); const [cost, setCost] = useState('');
  const [direction, setDirection] = useState('out'); const [reason, setReason] = useState('physical_count');
  const [notes, setNotes] = useState(''); const [error, setError] = useState('');
  const restock = mode === 'restock';
  async function save() {
    const qty = Number(quantity);
    if (!/^\d+$/.test(quantity) || qty < 1 || qty > 1000000 || (restock && !currency.safeParse(cost).success)
      || (!restock && reason === 'other' && !notes.trim()) || (cost && !currency.safeParse(cost).success)) {
      setError('Check the quantity, cost and required notes.'); return;
    }
    setError('');
    try {
      await mutation.mutateAsync({ path: '/products/' + p.id + (restock ? '/restock' : '/adjustments'),
        body: restock ? { key: key.current, quantity: qty, unitCost: cost, notes: notes || null }
          : { key: key.current, quantity: qty, direction, reason, notes: notes || null, unitCost: cost || null } });
      notify('success', restock ? 'Stock received' : 'Stock adjusted'); close();
    } catch (e) { setError(errorMessage(e)); }
  }
  return <PrecisionDialog open onOpenChange={v => { if (!v && !mutation.isPending) close(); }}
    title={restock ? 'Restock product' : 'Adjust stock'} description={p.name}
    actions={<><Button variant="outline" onClick={close} disabled={mutation.isPending}>Cancel</Button><Button state={mutation.isPending ? 'loading' : 'idle'} onClick={() => { void save(); }}>Confirm</Button></>}>
    <div className="business-form"><p className="muted">On hand {p.stock} · Reserved {p.reserved} · Average cost {money(p.averageCost)}</p>
      {!restock && <><PrecisionSelect label="Direction" value={direction} onChange={v => { setDirection(v); setReason('physical_count'); }}
        options={[{value:'in',label:'Stock in'},{value:'out',label:'Stock out'}]} />
        <PrecisionSelect label="Reason" value={reason} onChange={setReason} options={[
          {value:'physical_count',label:'Physical count correction'},{value:'other',label:'Other'},
          ...(direction === 'out' ? [{value:'damaged',label:'Damaged'},{value:'lost',label:'Lost'}] : []),
        ]} /></>}
      <Field label="Quantity" inputMode="numeric" value={quantity} onChange={e => setQuantity(e.target.value)} />
      {(restock || (direction === 'in' && !p.averageCost)) && <Field label="Unit purchase cost (PHP)" inputMode="decimal" value={cost} onChange={e => setCost(e.target.value)} />}
      <TextArea label="Notes" maxLength={500} value={notes} onChange={e => setNotes(e.target.value)} />
      {Number.isFinite(Number(quantity)) && <p className="help">New stock {p.stock + (restock || direction === 'in' ? 1 : -1) * Number(quantity)}
        {restock && cost && quantity ? ' · Batch cost ' + money(String(Number(cost) * Number(quantity))) : ''}</p>}
      {error && <p className="field-error" role="alert">{error}</p>}
    </div>
  </PrecisionDialog>;
}

type DialogMode = 'manage' | 'edit' | 'restock' | 'adjust' | 'archive' | 'restore' | 'delete';
function ProductGrid({ products, manage, search }: { products: Product[]; manage: (product: Product) => void; search: string }) {
  const [initialOrder] = useState(() => new Map(products.map((p, index) => [p.id, index])));
  const [finished, setFinished] = useState(() => new Set<string>());
  if (!products.length) return <EmptyState title={search ? 'No matching products' : 'No products'} description="Change the filters or add a product to get started." />;
  return <div className="product-grid">{products.map(p => <ProductCard key={p.id} index={initialOrder.get(p.id)} enter={initialOrder.has(p.id) && !finished.has(p.id)}
    onEntranceComplete={() => setFinished(old => old.has(p.id) ? old : new Set(old).add(p.id))} variant="editorial" name={p.name} volume={p.volumeMl + ' mL'}
    image={p.imageKey ? '/api/v1/products/' + p.id + '/image?v=' + p.version : undefined} price={money(p.sellingPrice)}
    cost={money(p.averageCost)} margin={p.averageCost === null ? '—' : money(String(Number(p.sellingPrice) - Number(p.averageCost)))}
    stock={p.stock-p.reserved} status={stockStatus(p)} archived={!!p.archivedAt} onManage={() => manage(p)} />)}</div>;
}
export function Products() {
  const [search, setSearch] = useState(''); const debounced = useDebounced(search);
  const [status, setStatus] = useState('active'); const [stock, setStock] = useState('all'); const [page, setPage] = useState(1);
  const [history, setHistory] = useState<string | null>(null);
  const [selected, setSelected] = useState<Product>(); const [mode, setMode] = useState<DialogMode | 'create'>();
  const [deleteError, setDeleteError] = useState('');
  const [deleteConflict, setDeleteConflict] = useState<'history' | 'reservations'>();
  const mutation = useBusinessMutation();
  const list = useQuery({ queryKey: ['business','products',debounced,status,stock,page], queryFn: ({signal}) =>
    request('/products' + queryString({ search: debounced, status, stock, page }) + (status === 'all' ? '&status=all' : ''), pageSchema(productSchema), {signal}), placeholderData: keepPreviousData });
  const summary = useQuery({ queryKey: ['business','inventory','summary'], queryFn: ({signal}) => request('/inventory/summary',summarySchema,{signal}) });
  const ready = usePageReady(!list.isPending);
  async function archive() {
    if (!selected || (mode !== 'archive' && mode !== 'restore')) return;
    try { await mutation.mutateAsync({path:'/products/' + selected.id + '/' + mode});
      notify('success', mode === 'archive' ? 'Product archived' : 'Product restored'); setMode(undefined);
    } catch (e) { notify('error',errorMessage(e)); }
  }
  async function deleteProduct() {
    if (!selected || mutation.isPending) return;
    setDeleteError('');
    const lastOnPage = list.data?.items.length === 1;
    try {
      await mutation.mutateAsync({ path: '/products/' + selected.id, method: 'DELETE' });
      if (lastOnPage && page > 1) setPage(page - 1);
      setMode(undefined); setSelected(undefined);
      notify('success', 'Product deleted');
    } catch (e) {
      if (e instanceof ApiFailure && e.code === 'PRODUCT_HAS_HISTORY') setDeleteConflict('history');
      else if (e instanceof ApiFailure && e.code === 'PRODUCT_HAS_RESERVATIONS') setDeleteConflict('reservations');
      else setDeleteError(errorMessage(e));
    }
  }
  if (history !== null) return <PageMotion><StockHistory initialProduct={history} onBack={() => setHistory(null)} /></PageMotion>;
  return <>
    <div className="business-heading"><PageHeading title="Products & Inventory" description="Manage your perfume catalog and stock." />
      <ToolbarMotion className="control-row"><Button variant="outline" onClick={() => setHistory('')}><ClockCounterClockwise size={19} /> Stock history</Button>
        <Button onClick={() => setMode('create')}><Plus size={19} /> Add product</Button></ToolbarMotion></div>
    <div className="business-stats">
      <StatisticsCard label="Active products" icon={Package} value={summary.data?.activeProducts} loading={!ready || summary.isPending} error={summary.isError ? errorMessage(summary.error) : undefined} spotlight />
      <StatisticsCard label="Available stock" icon={Stack} value={summary.data?.availableStock} loading={!ready || summary.isPending} spotlight />
      <StatisticsCard label="Out-of-stock products" icon={WarningCircle} value={summary.data?.outOfStock} loading={!ready || summary.isPending} spotlight />
    </div>
    <ToolbarMotion className="business-toolbar">
      <Field label="Search products" placeholder="Perfume name" value={search} onChange={e => {setSearch(e.target.value);setPage(1);}} />
      <PrecisionSelect label="Product status" value={status} onChange={v => {setStatus(v);setPage(1);}} options={[{value:'active',label:'Active'},{value:'archived',label:'Archived'},{value:'all',label:'All'}]} />
      <PrecisionSelect label="Stock status" value={stock} onChange={v => {setStock(v);setPage(1);}} options={[{value:'all',label:'All stock'},{value:'available',label:'Available'},{value:'out',label:'Out of stock'}]} />
    </ToolbarMotion>
    <QueryFeedback query={list} label="Products" />
    {queryPresentation(list).failed ? <EmptyState error title="Unable to load products" description={errorMessage(list.error)} action={<Button variant="outline" onClick={() => { void list.refetch(); }}>Retry</Button>} /> :
      !ready || queryPresentation(list).loading || !list.data ? <div className="product-grid">{[1,2,3].map(n => <ProductCard key={n} variant="editorial" name="" volume="" price="" cost="" margin="" stock={0} status="Available" loading />)}</div> :
      <ProductGrid products={list.data.items} search={search} manage={p => {setSelected(p);setMode('manage');}} />}
    {list.data && !list.isPlaceholderData && <Pagination page={page} total={Math.ceil(list.data.total / 20)} onChange={setPage} />}
    <DialogPresence>{(mode === 'create' || mode === 'edit') && <ProductForm key={mode === 'edit' ? selected?.id : 'new'} product={mode === 'edit' ? selected : undefined} close={() => setMode(undefined)} />}</DialogPresence>
    <DialogPresence>{selected && (mode === 'restock' || mode === 'adjust') && <StockDialog product={selected} mode={mode} close={() => setMode(undefined)} />}</DialogPresence>
    <DialogPresence>{selected && mode === 'manage' && <PrecisionDialog open onOpenChange={v => {if (!v) setMode(undefined);}} title={selected.name} description={selected.volumeMl + ' mL · ' + money(selected.sellingPrice)}>
      <div className="dialog-menu">
        {!selected.archivedAt && <><Button variant="outline" onClick={() => setMode('edit')}><PencilSimple size={18} /> Edit product</Button>
          <Button variant="outline" onClick={() => setMode('restock')}><ArrowLineDown size={18} /> Restock</Button>
          <Button variant="outline" onClick={() => setMode('adjust')}><SlidersHorizontal size={18} /> Adjust stock</Button></>}
        <Button variant="outline" onClick={() => {setHistory(selected.id);setMode(undefined);}}><ClockCounterClockwise size={18} /> Stock history</Button>
        <Button variant="outline" onClick={() => setMode(selected.archivedAt ? 'restore' : 'archive')}>
          {selected.archivedAt ? <ArrowUUpLeft size={18} /> : <Archive size={18} />}{selected.archivedAt ? 'Restore product' : 'Archive product'}</Button>
        <Button variant="ghost" onClick={() => {setDeleteError('');setDeleteConflict(selected.reserved > 0 ? 'reservations' : undefined);setMode('delete');}}><Trash size={18} /> Delete product</Button>
      </div></PrecisionDialog>}</DialogPresence>
    <DialogPresence>{selected && mode === 'delete' && <PrecisionDialog open destructive
      onOpenChange={v => {if (!v && !mutation.isPending) setMode('manage');}}
      title={deleteConflict ? 'Cannot delete product' : 'Delete ' + selected.name + ' permanently?'}
      description={deleteConflict === 'reservations' ? 'Resolve the pending sale before archiving or deleting this product.'
        : deleteConflict === 'history' ? 'This product is linked to a sale. Archive it to hide it from active inventory while preserving sales records.'
        : 'This will permanently remove the product, its current stock, inventory-only history and product image. This action cannot be undone.'}
      actions={<><Button variant="outline" disabled={mutation.isPending} onClick={() => setMode('manage')}>Cancel</Button>
        {deleteConflict === 'history' && !selected.archivedAt && <Button onClick={() => setMode('archive')}>Archive product</Button>}
        {!deleteConflict && <Button variant="destructive" state={mutation.isPending ? 'loading' : 'idle'} onClick={() => {void deleteProduct();}}>Delete product</Button>}</>}>
      {deleteError && <p className="field-error" role="alert">{deleteError}</p>}
    </PrecisionDialog>}</DialogPresence>
    <DialogPresence>{selected && (mode === 'archive' || mode === 'restore') && <PrecisionDialog open onOpenChange={v => {if (!v) setMode(undefined);}}
      title={mode === 'archive' ? 'Archive product?' : 'Restore product?'} description={selected.name + (mode === 'archive' ? ' will be hidden from active inventory. History is preserved. Pending reservations must be resolved first.' : ' will return to active inventory.')}
      actions={<><Button variant="outline" onClick={() => setMode('manage')}>Cancel</Button><Button state={mutation.isPending ? 'loading' : 'idle'} onClick={() => { void archive(); }}>Confirm</Button></>} />}</DialogPresence>
  </>;
}
