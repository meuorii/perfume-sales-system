import { DialogPresence } from '../../components/ui/DialogPresence';
import { currencyNumber } from './api';
import { useState } from 'react';
import { useForm, useWatch } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { queryPresentation } from '../../components/motion/lifecycle';
import type { ColumnDef } from '@tanstack/react-table';
import { Plus, Receipt, Wallet } from '@phosphor-icons/react';
import { PageHeading } from '../../components/layout/AppShell';
import { ViewportReveal } from '../../components/motion/patterns';
import { ToolbarMotion } from '../../components/motion/coordination';
import { usePageReady } from '../../components/motion/pageMotion';
import { Button, Field, PrecisionSelect, TextArea } from '../../components/ui/controls';
import { Pagination, StatisticsCard } from '../../components/ui/content';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { UtilityTable } from '../../components/ui/table';
import { manilaToday, money, useBusinessMutation, useDebounced } from '../business/api';
import { errorMessage } from '../auth/api';
import { categories, expensePage, periodPath, request, type Expense } from './api';
import { expenseFormSchema, voidReasonSchema, type ExpenseForm } from './expenseValidation';
import { PeriodControl } from './PeriodControl';
import { usePeriod } from './usePeriod';
function ExpenseEditor({expense,close}:{expense?:Expense;close:()=>void}) {
  const [key]=useState(()=>crypto.randomUUID()), mutation=useBusinessMutation();
  const [failure,setFailure]=useState('');
  const form=useForm<ExpenseForm>({resolver:zodResolver(expenseFormSchema),defaultValues:{
    description:expense?.description??'',category:expense?.category??'packaging',amount:expense?.amount??'',
    expenseDate:expense?.expenseDate??manilaToday(),notes:expense?.notes??'',
  }});
  const category=useWatch({control:form.control,name:'category'});
  const submit=form.handleSubmit(async values=>{
    setFailure('');
    try {
      const body={...values,notes:values.notes||null};
      await mutation.mutateAsync(expense?{path:'/expenses/'+expense.id,method:'PATCH',body:{version:expense.version,expense:body}}:
        {path:'/expenses',body:{key,expense:body}});
      notify('success',expense?'Expense updated':'Expense added');close();
    } catch(e){setFailure(errorMessage(e));}
  });
  return <PrecisionDialog open onOpenChange={v=>{if(!v&&!mutation.isPending)close();}} title={expense?'Edit expense':'Add expense'}
    description="Record an operating expense."
    actions={<><Button variant="outline" disabled={mutation.isPending} onClick={close}>Cancel</Button>
      <Button state={mutation.isPending?'loading':'idle'} onClick={()=>{void submit();}}>Save</Button></>}>
    <form className="business-form" onSubmit={submit}>
      <Field label="Description" maxLength={160} {...form.register('description')} error={form.formState.errors.description?.message} />
      <PrecisionSelect label="Category" value={category} options={[...categories]} onChange={v=>form.setValue('category',v as ExpenseForm['category'],{shouldValidate:true})} />
      <Field label="Amount (PHP)" inputMode="decimal" {...form.register('amount')} error={form.formState.errors.amount?.message} />
      <Field label="Expense date" type="date" {...form.register('expenseDate')} error={form.formState.errors.expenseDate?.message} />
      <TextArea label="Notes (optional)" maxLength={1000} {...form.register('notes')} />
      {failure && <p className="field-error" role="alert">{failure}</p>}
      <button type="submit" hidden />
    </form>
  </PrecisionDialog>;
}
function VoidExpense({expense,close}:{expense:Expense;close:()=>void}) {
  const [reason,setReason]=useState(''),[failure,setFailure]=useState('');
  const mutation=useBusinessMutation();
  async function submit() {
    const parsed=voidReasonSchema.safeParse(reason);
    if(!parsed.success){setFailure('Enter a reason up to 500 characters.');return;}
    try {await mutation.mutateAsync({path:'/expenses/'+expense.id+'/void',body:{version:expense.version,reason:parsed.data}});
      notify('success','Expense voided');close();} catch(e){setFailure(errorMessage(e));}
  }
  return <PrecisionDialog open destructive onOpenChange={v=>{if(!v&&!mutation.isPending)close();}} title="Void expense?"
    description={expense.description+' · '+money(expense.amount)}
    actions={<><Button variant="outline" onClick={close} disabled={mutation.isPending}>Cancel</Button>
      <Button variant="destructive" state={mutation.isPending?'loading':'idle'} onClick={()=>{void submit();}}>Void expense</Button></>}>
    <div className="business-form"><p className="muted">The record will remain in history and be excluded from totals.</p>
      <TextArea label="Void reason" value={reason} maxLength={500} onChange={e=>setReason(e.target.value)} />
      {failure && <p className="field-error" role="alert">{failure}</p>}</div>
  </PrecisionDialog>;
}
export function Expenses() {
  const state=usePeriod(),[search,setSearch]=useState(''),term=useDebounced(search);
  const [category,setCategory]=useState('all'),[status,setStatus]=useState('all');
  const [pagination,setPagination]=useState({key:'',page:1});
  const [editor,setEditor]=useState<Expense|'new'>(),[voiding,setVoiding]=useState<Expense>();
  const filterKey=JSON.stringify([state.period,term,category,status]);
  const page=pagination.key===filterKey?pagination.page:1;
  const query=useQuery({queryKey:['business','expenses',state.period,term,category,status,page],
    queryFn:()=>request(periodPath('/expenses',state.period,{search:term,category,status,page}),expensePage),enabled:state.valid,placeholderData:keepPreviousData});
  const ready=usePageReady(!state.valid || !query.isPending);
  const columns:ColumnDef<Expense,unknown>[]=[
    {header:'Date',accessorKey:'expenseDate'}, {header:'Description',accessorKey:'description'},
    {header:'Category',cell:({row})=>categories.find(c=>c.value===row.original.category)?.label},
    {header:'Amount',meta:{numeric:true},cell:({row})=>money(row.original.amount)},
    {header:'Status',cell:({row})=><span className={'status '+(row.original.status==='active'?'status-success':'status-danger')}><span aria-hidden />{row.original.status==='active'?'Active':'Voided'}</span>},
    {header:'Actions',cell:({row})=>row.original.status==='active'?<div className="control-row">
      <Button variant="outline" size="compact" onClick={()=>setEditor(row.original)}>Edit</Button>
      <Button variant="ghost" size="compact" onClick={()=>setVoiding(row.original)}>Void</Button></div>:
      <span className="help">{row.original.voidReason}</span>},
  ];
  return <>
    <div className="business-heading"><PageHeading title="Expenses" description="Operating expense history" />
      <ToolbarMotion><Button onClick={()=>setEditor('new')}><Plus size={18}/> Add expense</Button></ToolbarMotion></div>
    <ToolbarMotion className="insight-section"><PeriodControl state={state} /></ToolbarMotion>
    {state.valid && <>
      <div className="insight-metrics expense-metrics">
        <StatisticsCard label="Active expenses" icon={Wallet} value={query.data?Number(query.data.activeTotal):undefined} format={currencyNumber} loading={!ready || query.isPending} spotlight />
        <StatisticsCard label="Expense count" icon={Receipt} value={query.data?.activeCount} loading={!ready || query.isPending} spotlight />
      </div>
      <ToolbarMotion className="business-toolbar"><Field label="Search description" value={search} onChange={e=>setSearch(e.target.value)} />
        <PrecisionSelect label="Category" value={category} onChange={setCategory} options={[{value:'all',label:'All categories'},...categories]} />
        <PrecisionSelect label="Status" value={status} onChange={setStatus} options={[{value:'all',label:'All statuses'},{value:'active',label:'Active'},{value:'voided',label:'Voided'}]} /></ToolbarMotion>
      <ViewportReveal phase="recent"><QueryFeedback query={query} label="Expenses" /><UtilityTable title="Expense history" data={ready ? query.data?.items??[] : []} columns={columns} search="" onSearch={()=>{}}
        sorting={[]} onSorting={()=>{}} server hideSearch loading={!ready || queryPresentation(query).loading} error={queryPresentation(query).failed?errorMessage(query.error):undefined} /></ViewportReveal>
      {query.data && !query.isPlaceholderData && <Pagination page={page} total={Math.ceil(query.data.total/20)} onChange={n=>setPagination({key:filterKey,page:n})} />}
    </>}
    <DialogPresence>{editor && <ExpenseEditor expense={editor==='new'?undefined:editor} close={()=>setEditor(undefined)} />}</DialogPresence>
    <DialogPresence>{voiding && <VoidExpense expense={voiding} close={()=>setVoiding(undefined)} />}</DialogPresence>
  </>;
}
