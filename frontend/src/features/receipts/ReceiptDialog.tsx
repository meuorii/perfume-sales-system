import { useRef, useState } from 'react';
import { Button } from '../../components/ui/controls';
import { PrecisionDialog } from '../../components/ui/overlays';
import { DocumentReveal } from '../../components/motion/patterns';
import type { Sale } from '../business/api';

export function ReceiptDialog({ sale, close }: { sale: Sale; close: () => void }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [preview, setPreview] = useState<'loading' | 'ready' | 'error'>('loading');
  const url = '/api/v1/sales/' + sale.id + '/receipt.pdf';
  function print() {
    try {
      const receiptWindow = frame.current?.contentWindow;
      if (!receiptWindow || preview !== 'ready') throw new Error('Preview unavailable');
      receiptWindow.focus();
      receiptWindow.print();
    }
    catch { window.open(url, '_blank', 'noopener,noreferrer'); }
  }
  return <PrecisionDialog open onOpenChange={v => {if(!v)close();}} title="Sales acknowledgment" description={sale.receiptReference ?? ''} 
    actions={<><Button variant="outline" disabled={preview === 'loading'} onClick={print}>Print</Button>
      <a className="button button-primary button-standard" href={url} download={'hsi-receipt-' + sale.id + '.pdf'}>Download PDF</a></>}>
    <DocumentReveal><div className="receipt-preview">
      {preview === 'loading' && <p role="status" className="help">Loading receipt PDF…</p>}
      {preview === 'error' && <p role="alert" className="help">The preview could not be loaded. Open the PDF below.</p>}
      <iframe ref={frame} title="Sales acknowledgment PDF preview" className="receipt-frame" src={url}
        onLoad={() => setPreview('ready')} onError={() => setPreview('error')} />
    </div></DocumentReveal>
    <p className="help">If printing is unavailable in the preview, <a href={url} target="_blank" rel="noreferrer">open the PDF</a> and use its print control. Select 80 mm receipt paper in the printer dialog if needed.</p>
  </PrecisionDialog>;
}
