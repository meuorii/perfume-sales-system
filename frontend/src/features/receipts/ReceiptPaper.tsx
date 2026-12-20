import type { ReactNode } from 'react';
import logo from './receipt-logo.png';
import { type Receipt, receiptDate, receiptMoney, receiptPayment } from './receiptData';

function Pair({ label, children }: { label: string; children: ReactNode }) {
  return <div className="receipt-pair"><span>{label}</span><span>{children}</span></div>;
}

export function ReceiptPaper({ receipt }: { receipt: Receipt }) {
  const when = receiptDate(receipt.completedAt);
  const { display } = receipt;
  return <article className="receipt-paper" aria-label="Sales acknowledgment receipt">
    <header className="receipt-paper-header">
      <img src={logo} alt="HSI" width={384} height={384} />
      <h2>{display.businessName}</h2>
      <p>SALES ACKNOWLEDGMENT</p>
      {[display.address, display.contactEmail, display.contactNumber].filter(Boolean).map((value, index) => <p key={index}>{value}</p>)}
      {receipt.status === 'voided' && <strong className="receipt-void">VOIDED</strong>}
    </header>
    <section className="receipt-paper-section" aria-label="Receipt details">
      <dl className="receipt-references">
        <div><dt>Receipt</dt><dd>{receipt.reference}</dd></div>
        <div><dt>Sale</dt><dd>{receipt.saleReference}</dd></div>
      </dl>
      <Pair label="Date">{when.date}</Pair><Pair label="Time">{when.time}</Pair>
    </section>
    <section className="receipt-paper-section" aria-label="Purchased items">
      <h3 className="receipt-items-heading">Scent Purchases</h3>
      <ul className="receipt-items">{receipt.items.map((item, index) => <li key={index}>
        <div className="receipt-scent"><strong>{item.name}</strong><span> · {item.volumeMl} mL</span></div>
        <Pair label={item.quantity + ' × ' + receiptMoney(item.unitPrice)}>{receiptMoney(item.subtotal)}</Pair>
      </li>)}</ul>
    </section>
    <section className="receipt-paper-section" aria-label="Financial summary">
      <Pair label="Subtotal">{receiptMoney(receipt.subtotal)}</Pair>
      <Pair label="Discount">{receiptMoney(receipt.discount)}</Pair>
      <div className="receipt-total"><Pair label="TOTAL">{receiptMoney(receipt.total)}</Pair></div>
      <Pair label="Payment">{receiptPayment(receipt.paymentMethod)}</Pair>
      {receipt.amountReceived !== null && <Pair label="Received">{receiptMoney(receipt.amountReceived)}</Pair>}
      {receipt.changeAmount !== null && <Pair label="Change">{receiptMoney(receipt.changeAmount)}</Pair>}
      {receipt.paymentReference && <dl><dt>Payment reference</dt><dd>{receipt.paymentReference}</dd></dl>}
    </section>
    <footer className="receipt-paper-footer">{display.footer?.trim() ? display.footer : 'Thank you for your purchase!'}</footer>
  </article>;
}
