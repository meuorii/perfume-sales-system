import { DialogPresence } from '../../components/ui/DialogPresence';
import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import type { ColumnDef } from '@tanstack/react-table';
import { Button, Field, PrecisionSelect } from '../../components/ui/controls';
import { Pagination } from '../../components/ui/content';
import { UtilityTable } from '../../components/ui/table';
import { PrecisionDialog } from '../../components/ui/overlays';
import { PageHeading } from '../../components/layout/AppShell';
import { dateTime, money, movementSchema, pageSchema, productSchema, queryString, request, useDebounced, type Movement } from '../business/api';
import { errorMessage } from '../auth/api';
import { ToolbarMotion, PagePart } from '../../components/motion/coordination';
import { usePageReady } from '../../components/motion/pageMotion';
import { keepPreviousData } from '@tanstack/react-query';
import { QueryFeedback } from '../../components/ui/QueryFeedback';

const kinds: Record<string,string> = { opening:'Opening stock', restock:'Restock', adjustment_in:'Adjustment in', adjustment_out:'Adjustment out', sale:'Sale', sale_void:'Sale void reversal' };
export function StockHistory({ initialProduct, onBack }: { initialProduct: string; onBack: () => void }) {
  const [product, setProduct] = useState(initialProduct); const [kind, setKind] = useState('all');
  const [productSearch,setProductSearch] = useState(''); const productTerm=useDebounced(productSearch);
  const [from, setFrom] = useState(''); const [to, setTo] = useState(''); const [search, setSearch] = useState('');
  const term = useDebounced(search); const [page,setPage] = useState(1); const [selected,setSelected] = useState<Movement>();
  const query = useQuery({ queryKey:['business','movements',product,kind,from,to,term,page], queryFn:({signal}) =>
    request('/stock-movements' + queryString({ product,kind,from,to,search:term,page }),pageSchema(movementSchema),{signal}), placeholderData:keepPreviousData });
  const products=useQuery({queryKey:['business','movement-products',productTerm],queryFn:({signal})=>
    request('/products'+queryString({search:productTerm,limit:100})+'&status=all',pageSchema(productSchema),{signal})});
  const selectedProduct=useQuery({queryKey:['business','product',product],enabled:!!product,queryFn:({signal})=>
    request('/products/'+product,productSchema,{signal})});
  usePageReady(!query.isPending);
  const columns: ColumnDef<Movement,unknown>[] = [
    {header:'Date and time',accessorFn:r => dateTime(r.createdAt)}, {header:'Product',accessorKey:'productName'},
    {header:'Movement',cell:({row}) => kinds[row.original.kind]}, {header:'Quantity',cell:({row}) => (row.original.quantity>0?'+':'')+row.original.quantity,meta:{numeric:true}},
    {header:'Reason',accessorKey:'reason'}, {header:'Previous',accessorKey:'previousStock',meta:{numeric:true}}, {header:'New stock',accessorKey:'newStock',meta:{numeric:true}},
    {header:'Details',cell:({row}) => <Button variant="ghost" size="compact" onClick={() => setSelected(row.original)}>View</Button>},
  ];
  return <>
    <div className="business-heading"><PageHeading title="Stock history" description="Read-only inventory movements." /><ToolbarMotion><Button variant="outline" onClick={onBack}>Back to products</Button></ToolbarMotion></div>
    <ToolbarMotion className="business-toolbar">
      <Field label="Find product" value={productSearch} onChange={e=>setProductSearch(e.target.value)} />
      <PrecisionSelect label="Product" value={product || 'all'} onChange={v=>{setProduct(v==='all'?'':v);setPage(1);}}
        options={[{value:'all',label:'All products'}, ...(product && !products.data?.items.some(p=>p.id===product) ?
          [{value:product,label:selectedProduct.data?.name ?? 'Selected product'}] : []),
          ...(products.data?.items.map(p=>({value:p.id,label:p.name})) ?? [])]} />
      <PrecisionSelect label="Movement type" value={kind} onChange={v => {setKind(v);setPage(1);}} options={[{value:'all',label:'All movements'},...Object.entries(kinds).map(([value,label])=>({value,label}))]} />
      <Field label="From" type="date" value={from} onChange={e => {setFrom(e.target.value);setPage(1);}} />
      <Field label="To" type="date" value={to} onChange={e => {setTo(e.target.value);setPage(1);}} />
      {product && <Button variant="outline" onClick={() => {setProduct('');setPage(1);}}>Show all products</Button>}
    </ToolbarMotion>
    <PagePart phase="recent"><QueryFeedback query={query} label="Movements" /><UtilityTable title="Movements" data={query.data?.items ?? []} columns={columns} search={search} onSearch={v => {setSearch(v);setPage(1);}}
      sorting={[]} onSorting={() => {}} server loading={query.isPending} error={query.isError && !query.data ? errorMessage(query.error) : undefined} /></PagePart>
    {query.data && !query.isPlaceholderData && <Pagination page={page} total={Math.ceil(query.data.total/20)} onChange={setPage} />}
    <DialogPresence>{selected && <PrecisionDialog open onOpenChange={v => {if(!v)setSelected(undefined);}} title="Movement details" description={selected.productName}>
      <dl className="business-dl"><div><dt>Type</dt><dd>{kinds[selected.kind]}</dd></div><div><dt>Date</dt><dd>{dateTime(selected.createdAt)}</dd></div>
        <div><dt>Quantity</dt><dd>{selected.quantity}</dd></div><div><dt>Unit cost</dt><dd>{money(selected.unitCost)}</dd></div>
        <div><dt>Value</dt><dd>{money(selected.value)}</dd></div><div><dt>Valuation</dt><dd>{selected.valuation.replaceAll('_',' ')}</dd></div>
        {selected.notes && <div><dt>Notes</dt><dd>{selected.notes}</dd></div>}</dl>
    </PrecisionDialog>}</DialogPresence>
  </>;
}
