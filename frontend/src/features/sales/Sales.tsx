import { DialogPresence } from '../../components/ui/DialogPresence';
import { useRef, useState } from 'react';
import { useSearchParams } from 'react-router';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { queryPresentation } from '../../components/motion/lifecycle';
import type { ColumnDef } from '@tanstack/react-table';
import { Plus, Receipt, Clock, ShoppingBag } from '@phosphor-icons/react';
import { Button, Field, PrecisionSelect, TextArea } from '../../components/ui/controls';
import { Pagination, StatisticsCard, StatusBadge, type Status } from '../../components/ui/content';
import { UtilityTable } from '../../components/ui/table';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { PageHeading } from '../../components/layout/AppShell';
import { ViewportReveal } from '../../components/motion/patterns';
import { PageMotion, ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady } from '../../components/motion/pageMotion';
import { errorMessage } from '../auth/api';
import { dateTime, detailSchema, manilaToday, money, queryString, request, salePageSchema, useBusinessMutation, useDebounced, type Sale, type SaleDetail } from '../business/api';
import { ReceiptDialog } from '../receipts/ReceiptDialog';
import { SaleEntry, paymentOptions } from './SaleEntry';

const labels:Record<string,Status>={pending:'Pending',completed:'Completed',cancelled:'Cancelled',voided:'Voided'};
const methods:Record<string,string>={cash:'Cash',gcash:'GCash',bank:'Manual bank transfer'};
function monthStart() {
  const d=new Date(manilaToday()+'T00:00:00Z'); d.setUTCDate(d.getUTCDate()-29); return d.toISOString().slice(0,10);
}
function SaleAction({ sale, action, close }: { sale:Sale; action:'complete'|'cancel'|'void'; close:()=>void }) {
  const [amount,setAmount]=useState(sale.amountReceived??''); const [reason,setReason]=useState(''); const [error,setError]=useState('');
  const key=useRef(crypto.randomUUID()); const mutation=useBusinessMutation();
  async function confirm() {
    if(action==='void' && !reason.trim()){setError('Enter a reason for voiding this sale.');return;}
    if(action==='complete' && sale.paymentMethod==='cash' && (!/^\d{1,10}(\.\d{1,2})?$/.test(amount) || Number(amount)<Number(sale.total))) {
      setError('Cash received must cover the total.');return;
    }
    try {
      await mutation.mutateAsync({path:'/sales/'+sale.id+'/'+action,body:action==='cancel'?undefined:{
        key:key.current, amountReceived:action==='complete' && sale.paymentMethod==='cash' ? amount : null,
        reason:action==='void'?reason.trim():null,
      }});
      notify('success',action==='complete'?'Sale completed':action==='cancel'?'Sale cancelled':'Sale voided');close();
    } catch(e){setError(errorMessage(e));}
  }
  return <PrecisionDialog open onOpenChange={v=>{if(!v&&!mutation.isPending)close();}} destructive={action!=='complete'}
    title={action==='complete'?'Complete sale?':action==='cancel'?'Cancel pending sale?':'Void completed sale?'}
    description={sale.reference+' · '+money(sale.total)}
    actions={<><Button variant="outline" disabled={mutation.isPending} onClick={close}>Back</Button>
      <Button variant={action==='complete'?'primary':'destructive'} state={mutation.isPending?'loading':'idle'} onClick={()=>{void confirm();}}>Confirm</Button></>}>
    <div className="business-form">
      {action==='complete' && sale.paymentMethod==='cash' && <Field label="Amount received (PHP)" inputMode="decimal" value={amount} onChange={e=>setAmount(e.target.value)} />}
      {action==='void' && <><p className="muted">Stock will be restored and the receipt retained as voided.</p>
        <TextArea label="Void reason" maxLength={500} value={reason} onChange={e=>setReason(e.target.value)} /></>}
      {action==='cancel' && <p className="muted">Reserved stock will be released.</p>}
      {error && <p className="field-error" role="alert">{error}</p>}
    </div>
  </PrecisionDialog>;
}
function Details({ id, close, edit, receipt, action }: {id:string;close:()=>void;edit:(d:SaleDetail)=>void;receipt:(s:Sale)=>void;action:(a:'complete'|'cancel'|'void',s:Sale)=>void}) {
  const query=useQuery({queryKey:['business','sale',id],queryFn:({signal})=>request('/sales/'+id,detailSchema,{signal})});
  const d=query.data; const s=d?.sale;
  return <PrecisionDialog open onOpenChange={v=>{if(!v)close();}} title="Sale details" description={s?.reference??'Loading sale'}
    actions={s && <>
      {s.status==='pending' && <><Button variant="outline" onClick={()=>edit(d)}>Edit</Button><Button variant="outline" onClick={()=>action('cancel',s)}>Cancel sale</Button><Button onClick={()=>action('complete',s)}>Complete</Button></>}
      {(s.status==='completed'||s.status==='voided') && <Button variant="outline" onClick={()=>receipt(s)}>View receipt</Button>}
      {s.status==='completed' && <Button variant="destructive" onClick={()=>action('void',s)}>Void sale</Button>}
    </>}>
    {query.isPending ? <p role="status">Loading sale…</p> : query.isError ? <p role="alert">{errorMessage(query.error)} <Button variant="outline" onClick={()=>{void query.refetch();}}>Retry</Button></p> :
      d && s && <div className="business-form">
        <div className="spread"><StatusBadge status={labels[s.status]} /><span className="help">{dateTime(s.createdAt)}</span></div>
        {d.items.map(i=><div key={i.productId} className="sale-product-row"><div><strong>{i.productName}</strong>
          <p className="help">{i.volumeMl} mL · {i.quantity} × {money(i.unitPrice)}</p></div><span className="numeric">{money(i.subtotal)}</span></div>)}
        <dl className="business-dl"><div><dt>Subtotal</dt><dd>{money(s.subtotal)}</dd></div><div><dt>Discount</dt><dd>{money(s.discount)}</dd></div>
          <div><dt>Total</dt><dd>{money(s.total)}</dd></div><div><dt>Payment</dt><dd>{methods[s.paymentMethod]}</dd></div>
          {s.amountReceived && <div><dt>Received</dt><dd>{money(s.amountReceived)}</dd></div>}
          {s.changeAmount && <div><dt>Change</dt><dd>{money(s.changeAmount)}</dd></div>}
          {s.paymentReference && <div><dt>Reference</dt><dd>{s.paymentReference}</dd></div>}</dl>
        <div><h3>Status history</h3>{d.events.map((e,n)=><p className="help" key={n}>{e.status} · {dateTime(e.createdAt)} {e.reason && '· '+e.reason}</p>)}</div>
      </div>}
  </PrecisionDialog>;
}
export function Sales() {
  const [search,setSearch]=useState('');const term=useDebounced(search);
  const [status,setStatus]=useState('all');const [payment,setPayment]=useState('all');
  const [from,setFrom]=useState(monthStart);const [to,setTo]=useState(manilaToday);const [page,setPage]=useState(1);
  const [params,setParams]=useSearchParams();
  const [entry,setEntry]=useState<SaleDetail | 'new'>();
  const [selected,setSelected]=useState<string|undefined>(()=>{const id=params.get('detail');return id&&/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)?id:undefined;});
  function closeDetails(){setSelected(undefined);if(params.has('detail')){params.delete('detail');setParams(params,{replace:true});}}
  const [receipt,setReceipt]=useState<Sale>();const [action,setAction]=useState<{type:'complete'|'cancel'|'void';sale:Sale}>();
  const query=useQuery({queryKey:['business','sales',term,status,payment,from,to,page],queryFn:({signal})=>
    request('/sales'+queryString({search:term,status,payment,from,to,page}),salePageSchema,{signal}),placeholderData:keepPreviousData});
  const ready=usePageReady(!query.isPending);
  const columns:ColumnDef<Sale,unknown>[]=[
    {header:'Sale reference',accessorKey:'reference',cell:({row})=><Button variant="ghost" size="compact" onClick={()=>setSelected(row.original.id)}>{row.original.reference.slice(0,14)}…</Button>},
    {header:'Date',cell:({row})=>dateTime(row.original.createdAt)},
    {header:'Status',cell:({row})=><StatusBadge status={labels[row.original.status]} />},
    {header:'Payment',cell:({row})=>methods[row.original.paymentMethod]},
    {header:'Total',cell:({row})=>money(row.original.total),meta:{numeric:true}},
    {header:'Actions',cell:({row})=><Button variant="outline" size="compact" onClick={()=>setSelected(row.original.id)}>View</Button>},
  ];
  if(entry) return <PageMotion><SaleEntry initial={entry==='new'?undefined:entry} close={()=>setEntry(undefined)} /></PageMotion>;
  return <>
    <div className="business-heading"><PageHeading title="Sales" description="Record sales and manage acknowledgments." />
      <ToolbarMotion><Button onClick={()=>setEntry('new')}><Plus size={19} /> New sale</Button></ToolbarMotion></div>
    <div className="business-stats">
      <StatisticsCard label="Completed sales" icon={ShoppingBag} value={query.data?.completedCount} loading={!ready || query.isPending} spotlight />
      <StatisticsCard label="Completed total" icon={Receipt} value={query.data?Number(query.data.completedTotal):undefined} format={n=>money(String(n))} loading={!ready || query.isPending} spotlight />
      <StatisticsCard label="Pending sales" icon={Clock} value={query.data?.pendingCount} loading={!ready || query.isPending} spotlight />
    </div>
    <ToolbarMotion className="business-toolbar">
      <PrecisionSelect label="Status" value={status} onChange={v=>{setStatus(v);setPage(1);}} options={[{value:'all',label:'All statuses'},...Object.entries(labels).map(([value,label])=>({value,label}))]} />
      <PrecisionSelect label="Payment" value={payment} onChange={v=>{setPayment(v);setPage(1);}} options={[{value:'all',label:'All methods'},...paymentOptions]} />
      <Field label="From" type="date" value={from} onChange={e=>{setFrom(e.target.value);setPage(1);}} />
      <Field label="To" type="date" value={to} onChange={e=>{setTo(e.target.value);setPage(1);}} />
    </ToolbarMotion>
    <ViewportReveal phase="recent"><QueryFeedback query={query} label="Sales" /><UtilityTable title="Sales history" description="Dates use Asia/Manila." data={ready ? query.data?.items??[] : []} columns={columns}
      search={search} onSearch={v=>{setSearch(v);setPage(1);}} sorting={[]} onSorting={()=>{}} server loading={!ready || queryPresentation(query).loading}
      error={queryPresentation(query).failed?errorMessage(query.error):undefined} /></ViewportReveal>
    {query.data && !query.isPlaceholderData && <Pagination page={page} total={Math.ceil(query.data.total/20)} onChange={setPage} />}
    <DialogPresence>{selected && <Details id={selected} close={closeDetails}
      edit={d=>{setSelected(undefined);setEntry(d);}} receipt={s=>{setSelected(undefined);setReceipt(s);}}
      action={(type,sale)=>{setSelected(undefined);setAction({type,sale});}} />}</DialogPresence>
    <DialogPresence>{receipt && <ReceiptDialog sale={receipt} close={()=>setReceipt(undefined)} />}</DialogPresence>
    <DialogPresence>{action && <SaleAction sale={action.sale} action={action.type} close={()=>{setSelected(action.sale.id);setAction(undefined);}} />}</DialogPresence>
  </>;
}
