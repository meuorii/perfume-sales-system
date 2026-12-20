import { useEffect, useRef, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { motion, useReducedMotion } from 'motion/react';
import { FilePdf, Image as ImageIcon, Printer } from '@phosphor-icons/react';
import { Button } from '../../components/ui/controls';
import { PrecisionDialog } from '../../components/ui/overlays';
import { ease, timing } from '../../components/motion/patterns';
import { request, type Sale } from '../business/api';
import { ReceiptPaper } from './ReceiptPaper';
import { receiptSchema } from './receiptData';
import { fetchReceiptFile, printReceipt, receiptUrl, saveReceiptFile } from './receiptActions';

export function ReceiptDialog({ sale, close }: { sale: Sale; close: () => void }) {
  const receipt = useQuery({
    queryKey: ['business', 'receipt', sale.id],
    queryFn: ({ signal }) => request('/sales/' + sale.id + '/receipt', receiptSchema, { signal }),
    refetchOnWindowFocus: false,
  });
  const operation = useRef<AbortController | null>(null);
  const studio = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();
  const [busy, setBusy] = useState<'pdf' | 'png' | 'print' | null>(null);
  const [feedback, setFeedback] = useState<{ error: boolean; message: string }>();
  const [parts, setParts] = useState(1);
  useEffect(() => () => { operation.current?.abort(); }, []);

  async function run(action: 'pdf' | 'png' | 'print', part = 1) {
    if (operation.current || !receipt.data) return;
    const controller = new AbortController();
    operation.current = controller;
    setBusy(action);
    setFeedback(undefined);
    try {
      if (action === 'print') {
        if (!studio.current) throw new Error('Receipt preview is unavailable.');
        await printReceipt(sale.id, controller.signal, studio.current);
      } else {
        const file = await fetchReceiptFile(sale.id, action, part, controller.signal);
        saveReceiptFile(file.blob, receipt.data.reference, action, part, file.parts);
        if (action === 'png') setParts(file.parts);
        setFeedback({ error: false, message: action === 'png' && file.parts > 1
          ? 'Part ' + part + ' of ' + file.parts + ' is ready. Use the buttons below for the complete receipt.'
          : 'Download started.' });
      }
    } catch (error) {
      if (!controller.signal.aborted) setFeedback({ error: true,
        message: error instanceof Error ? error.message : 'Export failed. Please try again.' });
    } finally {
      if (!controller.signal.aborted) setBusy(null);
      operation.current = null;
    }
  }

  return <PrecisionDialog open onOpenChange={v => { if (!v) close(); }}
    title="Sales acknowledgment" description={sale.receiptReference ?? 'Receipt preview'}
    actions={<>
      <Button variant="outline" aria-label="Download PDF" state={busy === 'pdf' ? 'loading' : undefined} disabled={!!busy || !receipt.data} onClick={() => { void run('pdf'); }}><FilePdf size={19} aria-hidden /> Download PDF</Button>
      <Button variant="outline" aria-label="Download Image" state={busy === 'png' ? 'loading' : undefined} disabled={!!busy || !receipt.data} onClick={() => { void run('png'); }}><ImageIcon size={19} aria-hidden /> Download Image</Button>
      <Button aria-label="Print" state={busy === 'print' ? 'loading' : undefined} disabled={!!busy || !receipt.data} onClick={() => { void run('print'); }}><Printer size={19} aria-hidden /> Print</Button>
      {parts > 1 && <div className="receipt-export-parts"><span>PNG parts</span>
        {Array.from({ length: parts }, (_, i) => <Button key={i} variant="outline" size="compact" disabled={!!busy}
          onClick={() => { void run('png', i + 1); }}>Part {i + 1}</Button>)}</div>}
      {feedback && <p className="receipt-feedback" role={feedback.error ? 'alert' : 'status'}>{feedback.message}</p>}
      <p className="receipt-feedback help"><a href={receiptUrl(sale.id, 'pdf')} target="_blank" rel="noreferrer">Open PDF</a> for alternate printing. Select 80 mm paper in the printer dialog if needed.</p>
    </>}>
    <div ref={studio} className="receipt-studio">
      {receipt.isPending ? <div className="receipt-skeleton" role="status" aria-label="Loading receipt">
        <span /><span /><span /><span /><span />
      </div> : receipt.isError && !receipt.data ? <div className="receipt-load-error" role="alert">
        <p>Unable to load the receipt.</p><Button variant="outline" onClick={() => { void receipt.refetch(); }}>Retry</Button>
      </div> : receipt.data && <motion.div initial={reduced ? false : { opacity: 0, y: 4 }}
        animate={{ opacity: 1, y: 0 }} transition={{ duration: timing.button, ease }}>
        <ReceiptPaper receipt={receipt.data} />
      </motion.div>}
    </div>
  </PrecisionDialog>;
}
