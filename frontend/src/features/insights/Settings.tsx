import { DialogPresence } from '../../components/ui/DialogPresence';
import { useState } from 'react';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { useQuery } from '@tanstack/react-query';
import { z } from 'zod';
import { useNavigate } from 'react-router';
import { PageHeading } from '../../components/layout/AppShell';
import { usePageReady, usePagePart } from '../../components/motion/pageMotion';
import { QueryFeedback } from '../../components/ui/QueryFeedback';
import { Skeleton } from '../../components/ui/content';
import { Button, Field, PasswordField, TextArea } from '../../components/ui/controls';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { Segmented } from '../../components/ui/segmented';
import { useTheme, type Preference } from '../../app/theme';
import { queryClient, sessionKey, useSession } from '../auth/queries';
import { changePassword, errorMessage } from '../auth/api';
import { useBusinessMutation } from '../business/api';
import { businessSettings, receiptSettings, request } from './api';
import { QueryError } from './shared';
import { InquirySettings } from '../scents/InquirySettings';
import { businessForm, receiptForm, passwordForm } from './settingsValidation';
function BusinessEditor({data,close}:{data:z.infer<typeof businessSettings>;close:()=>void}) {
  const mutation=useBusinessMutation(),[failure,setFailure]=useState('');
  const form=useForm({resolver:zodResolver(businessForm),defaultValues:{businessName:data.businessName,contactNumber:data.contactNumber??'',
    contactEmail:data.contactEmail??'',businessAddress:data.businessAddress??''}});
  const submit=form.handleSubmit(async v=>{try {await mutation.mutateAsync({path:'/settings/business',method:'PATCH',body:{
    ...v,contactNumber:v.contactNumber||null,contactEmail:v.contactEmail||null,businessAddress:v.businessAddress||null,version:data.version}});
    notify('success','Business information saved');close();} catch(e){setFailure(errorMessage(e));}});
  return <PrecisionDialog open onOpenChange={v=>{if(!v&&!mutation.isPending)close();}} title="Edit business information" description="Business identification and contact details."
    actions={<><Button variant="outline" onClick={close} disabled={mutation.isPending}>Cancel</Button><Button state={mutation.isPending?'loading':'idle'} onClick={()=>{void submit();}}>Save</Button></>}>
    <form className="business-form" onSubmit={submit}>
      <Field label="Business name" {...form.register('businessName')} error={form.formState.errors.businessName?.message} />
      <Field label="Contact number (optional)" {...form.register('contactNumber')} error={form.formState.errors.contactNumber?.message} />
      <Field label="Contact email (optional)" type="email" {...form.register('contactEmail')} error={form.formState.errors.contactEmail?.message} />
      <Field label="Business address (optional)" {...form.register('businessAddress')} error={form.formState.errors.businessAddress?.message} />
      {failure&&<p role="alert" className="field-error">{failure}</p>}<button hidden type="submit" />
    </form>
  </PrecisionDialog>;
}
function ReceiptEditor({data,close}:{data:z.infer<typeof receiptSettings>;close:()=>void}) {
  const mutation=useBusinessMutation(),[failure,setFailure]=useState('');
  const form=useForm({resolver:zodResolver(receiptForm),defaultValues:{receiptName:data.receiptName??'',receiptShowContacts:data.receiptShowContacts,receiptFooter:data.receiptFooter??''}});
  const submit=form.handleSubmit(async v=>{try {await mutation.mutateAsync({path:'/settings/receipts',method:'PATCH',body:{
    ...v,receiptName:v.receiptName||null,receiptFooter:v.receiptFooter||null,version:data.version}});
    notify('success','Receipt settings saved');close();} catch(e){setFailure(errorMessage(e));}});
  return <PrecisionDialog open onOpenChange={v=>{if(!v&&!mutation.isPending)close();}} title="Receipt settings" description="Changes apply to future completed sales."
    actions={<><Button variant="outline" onClick={close} disabled={mutation.isPending}>Cancel</Button><Button state={mutation.isPending?'loading':'idle'} onClick={()=>{void submit();}}>Save</Button></>}>
    <form className="business-form" onSubmit={submit}>
      <Field label="Receipt business name (optional)" help="Leave blank to use the business name." {...form.register('receiptName')} error={form.formState.errors.receiptName?.message} />
      <label className="inline-icon"><input type="checkbox" {...form.register('receiptShowContacts')} /> Show business contact details</label>
      <TextArea label="Receipt footer (optional)" {...form.register('receiptFooter')} />
      {form.formState.errors.receiptFooter&&<p className="field-error">{form.formState.errors.receiptFooter.message}</p>}
      {failure&&<p role="alert" className="field-error">{failure}</p>}<button hidden type="submit" />
    </form>
  </PrecisionDialog>;
}
function PasswordEditor({close}:{close:()=>void}) {
  const session=useSession(),navigate=useNavigate();
  const [visible,setVisible]=useState(false),[pending,setPending]=useState(false),[failure,setFailure]=useState('');
  const form=useForm({resolver:zodResolver(passwordForm),defaultValues:{currentPassword:'',newPassword:'',confirmation:''}});
  const submit=form.handleSubmit(async v=>{
    if(!session.data||pending)return;
    setPending(true);setFailure('');
    try {await changePassword(session.data.csrfToken,v.currentPassword,v.newPassword);
      await queryClient.cancelQueries();queryClient.clear();queryClient.setQueryData(sessionKey,null);
      notify('success','Password changed. Sign in again.');navigate('/login',{replace:true});}
    catch(e){setFailure(errorMessage(e));} finally{setPending(false);}
  });
  return <PrecisionDialog open onOpenChange={v=>{if(!v&&!pending)close();}} title="Change password" description="All sessions will be signed out after changing your password."
    actions={<><Button variant="outline" onClick={close} disabled={pending}>Cancel</Button><Button state={pending?'loading':'idle'} onClick={()=>{void submit();}}>Change password</Button></>}>
    <form className="business-form" onSubmit={submit}>
      <PasswordField label="Current password" autoComplete="current-password" visible={visible} onToggle={()=>setVisible(!visible)} {...form.register('currentPassword')} error={form.formState.errors.currentPassword?.message} />
      <PasswordField label="New password" autoComplete="new-password" visible={visible} onToggle={()=>setVisible(!visible)} {...form.register('newPassword')} error={form.formState.errors.newPassword?.message} />
      <PasswordField label="Confirm password" autoComplete="new-password" visible={visible} onToggle={()=>setVisible(!visible)} {...form.register('confirmation')} error={form.formState.errors.confirmation?.message} />
      {failure&&<p role="alert" className="field-error">{failure}</p>}<button hidden type="submit" />
    </form>
  </PrecisionDialog>;
}
export function Settings() {
  const theme=useTheme(),session=useSession();
  const [editor,setEditor]=useState<'business'|'receipts'|'password'>();
  const business=useQuery({queryKey:['business','settings','business'],queryFn:()=>request('/settings/business',businessSettings)});
  const receipts=useQuery({queryKey:['business','settings','receipts'],queryFn:()=>request('/settings/receipts',receiptSettings)});
  usePageReady(true);
  const panel = usePagePart('card');
  return <>
    <PageHeading title="Settings" description="Business, receipts and account preferences" />
    <div className="settings-grid insight-section">
      <InquirySettings />
      <section {...panel} className="content-card business-panel"><h2>Business information</h2>
        <QueryFeedback query={business} label="Business information" />
        {!business.data ? business.isPending?<div role="status" aria-label="Loading business information"><Skeleton className="sk-line" /><Skeleton className="sk-value" /></div>:<QueryError error={errorMessage(business.error)} retry={()=>{void business.refetch();}} />:
          <><p>{business.data.businessName}</p><p className="muted">{[business.data.contactNumber,business.data.contactEmail,business.data.businessAddress].filter(Boolean).join(' · ')||'No contact details'}</p>
            <Button variant="outline" onClick={()=>setEditor('business')}>Edit business information</Button></>}
      </section>
      <section {...panel} className="content-card business-panel"><h2>Receipt settings</h2>
        <QueryFeedback query={receipts} label="Receipt settings" />
        {!receipts.data ? receipts.isPending?<div role="status" aria-label="Loading receipt settings"><Skeleton className="sk-line" /><Skeleton className="sk-value" /></div>:<QueryError error={errorMessage(receipts.error)} retry={()=>{void receipts.refetch();}} />:
          <><p className="muted">Receipt name, contact display and footer.</p><Button variant="outline" onClick={()=>setEditor('receipts')}>Edit receipt settings</Button></>}
      </section>
      <section {...panel} className="content-card business-panel"><h2>Account security</h2><p className="muted">{session.data?.user.email}</p>
        <Button variant="outline" onClick={()=>setEditor('password')}>Change password</Button></section>
      <section {...panel} className="content-card business-panel"><h2>Appearance</h2><Segmented label="Appearance" value={theme.preference}
        onChange={v=>theme.setPreference(v as Preference)} options={[{value:'dark',label:'Dark'},{value:'light',label:'Light'},{value:'system',label:'System'}]} /></section>
    </div>
    <DialogPresence>{editor==='business'&&business.data&&<BusinessEditor data={business.data} close={()=>setEditor(undefined)} />}</DialogPresence>
    <DialogPresence>{editor==='receipts'&&receipts.data&&<ReceiptEditor data={receipts.data} close={()=>setEditor(undefined)} />}</DialogPresence>
    <DialogPresence>{editor==='password'&&<PasswordEditor close={()=>setEditor(undefined)} />}</DialogPresence>
  </>;
}
