import { useRef } from 'react';
import { Button } from '../../components/ui/controls';
import { PrecisionDialog } from '../../components/ui/overlays';
import { DocumentReveal } from '../../components/motion/patterns';
import type { Sale } from '../business/api';

export function ReceiptDialog({ sale, close }: { sale: Sale; close: () => void }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const url = '/api/v1/sales/' + sale.id + '/receipt.pdf';
  function print() {
    try { frame.current?.contentWindow?.focus(); frame.current?.contentWindow?.print(); }
    catch { window.open(url, '_blank', 'noopener,noreferrer'); }
  }
  return <PrecisionDialog open onOpenChange={v => {if(!v)close();}} title="Sales acknowledgment" description={sale.receiptReference ?? ''} 
    actions={<><Button variant="outline" onClick={print}>Print</Button>
      <a className="button button-primary button-standard" href={url} download={'hsi-receipt-' + sale.id + '.pdf'}>Download PDF</a></>}>
    <DocumentReveal><iframe ref={frame} title="Sales acknowledgment PDF preview" className="receipt-frame" src={url} /></DocumentReveal>
    <p className="help">If printing is unavailable in the preview, <a href={url} target="_blank" rel="noreferrer">open the PDF</a> and use its print control.</p>
  </PrecisionDialog>;
}
