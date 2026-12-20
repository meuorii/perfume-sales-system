import { DialogPresence } from '../../components/ui/DialogPresence';
import { useRef, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { MagnifyingGlass, Plus, X } from '@phosphor-icons/react';
import { Button, Field, PrecisionSelect, Quantity } from '../../components/ui/controls';
import { EmptyState, Pagination } from '../../components/ui/content';
import { AnimatedNumber } from '../../components/motion/patterns';
import { ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady, usePagePart } from '../../components/motion/pageMotion';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { PageHeading } from '../../components/layout/AppShell';
import { errorMessage } from '../auth/api';
import { money, pageSchema, productSchema, queryString, request, useBusinessMutation, useDebounced, type Product, type SaleDetail } from '../business/api';
import { cents } from '../business/amounts';

type CartLine = { id:string; name:string; volume:number; price:string; quantity:number; available:number };
export const paymentOptions = [{value:'cash',label:'Cash'},{value:'gcash',label:'GCash'},{value:'bank',label:'Manual bank transfer'}];
function display(n:number) { return money((n/100).toFixed(2)); }
export function SaleEntry({ initial, close }: { initial?: SaleDetail; close: () => void }) {
  const [cart,setCart] = useState<CartLine[]>(() => initial?.items.map(i=>({id:i.productId,name:i.productName,volume:i.volumeMl,price:i.unitPrice,quantity:i.quantity,available:i.quantity})) ?? []);
  const [search,setSearch] = useState(''); const term=useDebounced(search); const [page,setPage]=useState(1);
  const [discount,setDiscount] = useState(initial?.sale.discount ?? '0.00');
  const [method,setMethod] = useState<string>(initial?.sale.paymentMethod ?? 'cash');
  const [received,setReceived] = useState(initial?.sale.amountReceived ?? '');
  const [reference,setReference] = useState(initial?.sale.paymentReference ?? '');
  const [error,setError]=useState(''); const [confirm,setConfirm]=useState(false);
  const key=useRef(crypto.randomUUID()); const mutation=useBusinessMutation();
  const query=useQuery({queryKey:['business','sale-products',term,page],queryFn:({signal})=>request('/products'+queryString({search:term,status:'active',page}),pageSchema(productSchema),{signal})});
  usePageReady(true);
  const productsPanel=usePagePart('card',0), summaryPanel=usePagePart('card',1);
  const subtotal=cart.reduce((n,i)=>n+(cents(i.price)??0)*i.quantity,0);
  const disc=cents(discount); const total=disc===null ? subtotal : subtotal-disc;
  function add(p:Product) {
    const own=initial?.items.find(i=>i.productId===p.id)?.quantity ?? 0;
    const available=p.stock-p.reserved+own;
    if(available<=0){setError('This product has no available stock.');return;}
    setError('');
    setCart(old=>{
      const line=old.find(i=>i.id===p.id);
      return line ? old.map(i=>i.id===p.id ? {...i,available,quantity:Math.min(i.quantity+1,available)} : i)
        : [...old,{id:p.id,name:p.name,volume:p.volumeMl,price:p.sellingPrice,quantity:1,available}];
    });
  }
  async function save(complete:boolean) {
    setConfirm(false);
    if(!cart.length || disc===null || total<0 || (method==='cash' && received && cents(received)===null)
      || (complete && method==='cash' && (cents(received)??-1)<total) || reference.length>120) {
      setError('Check products, discount and payment details. Cash received must cover the total.');return;
    }
    const draft={items:cart.map(i=>({productId:i.id,quantity:i.quantity})),discount,paymentMethod:method,
      amountReceived:method==='cash' ? received || null : null,paymentReference:method==='cash' ? null : reference || null};
    setError('');
    try {
      await mutation.mutateAsync(initial ? {path:'/sales/'+initial.sale.id,method:'PATCH',body:{version:initial.sale.version,draft}}
        : {path:'/sales',body:{key:key.current,draft,complete}});
      notify('success',initial ? 'Pending sale updated' : complete ? 'Sale completed' : 'Sale saved as pending'); close();
    } catch(e) { setError(errorMessage(e)); }
  }
  return <>
    <div className="business-heading"><PageHeading title={initial?'Edit pending sale':'New sale'} description="Select products and record payment details." />
      <ToolbarMotion><Button variant="outline" disabled={mutation.isPending} onClick={close}>Back to sales</Button></ToolbarMotion></div>
    <div className="sale-layout">
      <section {...productsPanel} className="content-card business-panel"><h2>Products</h2>
        <Field label="Search products" placeholder="Perfume name" prefix={<MagnifyingGlass size={18} />} value={search} onChange={e=>{setSearch(e.target.value);setPage(1);}} />
        {query.isPending ? <p role="status">Loading products…</p> : query.isError ?
          <EmptyState error title="Unable to load products" description={errorMessage(query.error)} action={<Button onClick={()=>{void query.refetch();}}>Retry</Button>} /> :
          query.data.items.length===0 ? <EmptyState title="No products" description="Try another search." /> :
          <div className="sale-product-list">{query.data.items.map(p=><div className="sale-product-row" key={p.id}>
            <div><strong>{p.name}</strong><p className="help">{p.volumeMl} mL · {p.stock-p.reserved} available · {money(p.sellingPrice)}</p></div>
            <Button variant="outline" size="compact" disabled={p.stock-p.reserved<=0 && !initial?.items.some(i=>i.productId===p.id)} onClick={()=>add(p)} aria-label={'Add '+p.name}><Plus size={18} /> Add</Button>
          </div>)}</div>}
        {query.data && <Pagination page={page} total={Math.ceil(query.data.total/20)} onChange={setPage} />}
      </section>
      <section {...summaryPanel} className="content-card business-panel"><h2>Sale summary</h2>
        {cart.length===0 && <p className="muted">Add a product to begin.</p>}
        {cart.map(i=><div className="cart-line" key={i.id}><div className="spread"><strong>{i.name}</strong>
          <Button variant="ghost" size="icon" aria-label={'Remove '+i.name} onClick={()=>setCart(old=>old.filter(x=>x.id!==i.id))}><X size={18} /></Button></div>
          <Quantity label={'Quantity for '+i.name} value={i.quantity} min={1} max={Math.max(i.quantity,i.available)} onChange={q=>setCart(old=>old.map(x=>x.id===i.id?{...x,quantity:q}:x))} />
          <p className="help">{money(i.price)} each · {display((cents(i.price)??0)*i.quantity)}</p></div>)}
        <Field label="Discount (PHP)" inputMode="decimal" value={discount} onChange={e=>setDiscount(e.target.value)} />
        <PrecisionSelect label="Payment method" value={method} onChange={setMethod} options={paymentOptions} />
        {method==='cash' ? <Field label="Amount received (PHP)" inputMode="decimal" value={received} onChange={e=>setReceived(e.target.value)} /> :
          <Field label="Payment reference (optional)" maxLength={120} value={reference} onChange={e=>setReference(e.target.value)} />}
        <dl className="business-dl"><div><dt>Subtotal</dt><dd>{display(subtotal)}</dd></div><div><dt>Discount</dt><dd>{disc===null?'—':display(disc)}</dd></div>
          <div><dt>Estimated total</dt><dd><strong>{total<0?'—':<AnimatedNumber value={total/100} format={n=>money(n.toFixed(2))} />}</strong></dd></div>
          {method==='cash' && received && cents(received)!==null && (cents(received)??0)>=total && <div><dt>Change</dt><dd>{display((cents(received)??0)-total)}</dd></div>}</dl>
        <p className="help">The server confirms prices, availability and totals when saving.</p>
        {error && <p role="alert" className="field-error">{error}</p>}
        <div className="control-row"><Button variant="outline" disabled={mutation.isPending || !cart.length} onClick={()=>{void save(false);}}>Save pending</Button>
          {!initial && <Button disabled={mutation.isPending || !cart.length} onClick={()=>setConfirm(true)}>Complete sale</Button>}</div>
      </section>
    </div>
    <DialogPresence>{confirm && <PrecisionDialog open onOpenChange={setConfirm} title="Complete sale?" description="Stock will be deducted and a receipt assigned."
      actions={<><Button variant="outline" onClick={()=>setConfirm(false)}>Cancel</Button><Button onClick={()=>{void save(true);}}>Confirm sale</Button></>} />}</DialogPresence>
  </>;
}
