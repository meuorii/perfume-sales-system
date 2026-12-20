import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { z } from 'zod';
import { Button, Field } from '../../components/ui/controls';
import { PrecisionDialog, notify } from '../../components/ui/overlays';
import { errorMessage } from '../auth/api';
import { request, useBusinessMutation } from '../business/api';
import { safeInquiry } from './model';

const schema = z.object({ messengerUrl:z.string().nullable(), version:z.number() });
export function InquirySettings() {
  const query = useQuery({ queryKey:['business','settings','inquiry'], queryFn:({signal}) => request('/settings/inquiry',schema,{signal}) });
  const [editing,setEditing] = useState(false);
  const [value,setValue] = useState('');
  const [error,setError] = useState('');
  const mutation = useBusinessMutation();
  async function save() {
    if (!query.data) return;
    if (value.trim() && !safeInquiry(value.trim())) { setError('Enter a supported HTTPS Facebook or Messenger link.'); return; }
    try {
      await mutation.mutateAsync({ path:'/settings/inquiry', method:'PATCH', body:{messengerUrl:value.trim() || null,version:query.data.version} });
      notify('success','Inquiry link saved'); setEditing(false);
    } catch (e) { setError(errorMessage(e)); }
  }
  return <section className="content-card business-panel"><h2>Public inquiry</h2>
    {query.isPending ? <p role="status">Loading inquiry settings…</p> : query.isError ? <p role="alert">Unable to load inquiry settings. <button onClick={() => { void query.refetch(); }}>Retry</button></p>
      : <><p className="muted">{query.data.messengerUrl ?? 'No Messenger link configured.'}</p>
        <Button variant="outline" onClick={() => { setValue(query.data.messengerUrl ?? ''); setError(''); setEditing(true); }}>Edit inquiry link</Button></>}
    {editing && <PrecisionDialog open title="Messenger inquiry link" description="Only this link is shared on public scent pages."
      onOpenChange={v => { if (!v && !mutation.isPending) setEditing(false); }} actions={<>
        <Button variant="outline" onClick={() => setEditing(false)} disabled={mutation.isPending}>Cancel</Button>
        <Button state={mutation.isPending ? 'loading' : undefined} onClick={() => { void save(); }}>Save</Button></>}>
      <Field label="Facebook or Messenger HTTPS URL" value={value} onChange={e => setValue(e.target.value)} error={error} />
    </PrecisionDialog>}
  </section>;
}
