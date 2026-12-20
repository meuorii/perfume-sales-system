import { useRef, type ComponentType, type PointerEvent, type ReactNode } from 'react';
import { ArrowRight, ImageSquare, WarningCircle, Tray, ArrowLeft, CaretLeft, CaretRight } from '@phosphor-icons/react';
import type { IconProps } from '@phosphor-icons/react';
import { Button } from './controls';
import { AnimatedNumber, ContentState } from '../motion/patterns';
import { motion, useReducedMotion } from 'motion/react';
import { ease, timing } from '../motion/patterns';
import { usePageMotion, usePagePart } from '../motion/pageMotion';

export function Skeleton({ className = '' }: { className?: string }) {
  return <div className={'skeleton ' + className} aria-hidden />;
}
export function EmptyState({ title, description, action, error = false }: { title: string; description: string; action?: ReactNode; error?: boolean }) {
  const Icon = error ? WarningCircle : Tray;
  return <div className={'empty-state' + (error ? ' error-state' : '')} role={error ? 'alert' : undefined}>
    <span className="context-icon"><Icon size={24} weight="duotone" aria-hidden /></span>
    <h3>{title}</h3><p className="muted">{description}</p>{action}
  </div>;
}
export type Status = 'Paid' | 'Completed' | 'Pending' | 'Cancelled' | 'Voided' | 'Available' | 'Out of stock' | 'Archived';
const statusTone: Record<Status, string> = { Paid: 'success', Completed: 'success', Pending: 'warning', Cancelled: 'neutral', Voided: 'danger', Available: 'success', 'Out of stock': 'danger', Archived: 'neutral' };
export function StatusBadge({ status }: { status: Status }) {
  return <span className={'status status-' + statusTone[status]}><span aria-hidden />{status}</span>;
}
export function StatisticsCard({ label, value, icon: Icon, support, trend, sparkline, loading, error, spotlight = false, format, contentReveal = true }: {
  label: string; value?: number; icon: ComponentType<IconProps>; support?: string; trend?: string; sparkline?: number[];
  loading?: boolean; error?: string; spotlight?: boolean; format?: (n: number) => string; contentReveal?: boolean;
}) {
  const page = usePageMotion();
  const part = usePagePart('card');
  const card = useRef<HTMLDivElement>(null);
  function point(e: PointerEvent<HTMLDivElement>) {
    if (!spotlight || loading || e.pointerType !== 'mouse' || !matchMedia('(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)').matches) return;
    const rect = e.currentTarget.getBoundingClientRect();
    card.current?.style.setProperty('--pointer-x', (e.clientX - rect.left) + 'px');
    card.current?.style.setProperty('--pointer-y', (e.clientY - rect.top) + 'px');
  }
  const defaultFormat = (n: number) => new Intl.NumberFormat('en-PH').format(n);
  const min = sparkline?.length ? Math.min(...sparkline) : 0;
  const max = sparkline?.length ? Math.max(...sparkline) : 0;
  const points = sparkline?.map((n, i) => (i / Math.max(1, sparkline.length - 1) * 100) + ',' + (28 - (n - min) / (max - min || 1) * 24)).join(' ');
  return <div {...part} ref={card} onPointerMove={point} className={'content-card stats-card' + (spotlight && !loading ? ' spotlight lift' : '')}>
    <div className="stats-top"><span className="context-icon"><Icon size={24} weight="duotone" aria-hidden /></span>
      {trend && <span className="muted">{trend}</span>}</div>
    <ContentState loading={Boolean(loading)} reveal={contentReveal && !page} placeholder={<div className="stats-loading" aria-label="Loading metric" role="status"><Skeleton className="sk-line" /><Skeleton className="sk-value" /></div>}>
      {error ? <p className="field-error" role="alert">{error}</p> : <>
        <p className="muted">{label}</p><div className="metric-value">{value === undefined ? '—' : <AnimatedNumber value={value} format={format ?? defaultFormat} />}</div>
        {support && <p className="help">{support}</p>}
        {points && <svg className="sparkline" viewBox="0 0 100 32" role="img" aria-label="Supplied metric trend"><polyline points={points} fill="none" stroke="currentColor" strokeWidth="1.5" /></svg>}
      </>}
    </ContentState>
  </div>;
}
export function ProductCard({ name, image, volume, price, cost, margin, stock, status, archived, loading, onManage, onContext, variant = 'standard', enter = false, index, onEntranceComplete }: {
  name: string; image?: string; volume: string; price: string; cost: string; margin: string; stock: number; status: Status;
  archived?: boolean; loading?: boolean; onManage?: () => void; onContext?: () => void;
  variant?: 'standard' | 'editorial'; enter?: boolean; index?: number; onEntranceComplete?: () => void;
}) {
  const reduced = useReducedMotion();
  const page = usePageMotion();
  const part = usePagePart('card', index);
  const editorial = variant === 'editorial';
  const cardClass = 'content-card product-card' + (editorial ? ' product-card-editorial' : '');
  if (loading) return <div className={cardClass} aria-label="Loading product" role="status"><Skeleton className="product-stage" /><div className={'product-content' + (editorial ? ' product-content-editorial' : '')}><Skeleton className="sk-line" /><Skeleton className="sk-value" />{editorial && <><Skeleton className="sk-line" /><Skeleton className="sk-value" /></>}</div></div>;
  return <motion.article {...(enter ? part : {})} onAnimationEnd={event => { if (event.target === event.currentTarget) onEntranceComplete?.(); }}
    initial={enter && !reduced && !page ? { opacity: .75 } : false} animate={page ? undefined : { opacity: 1 }} transition={{ duration: timing.button, ease }} className={cardClass + (onManage || onContext ? ' lift' : '')}>
    <div className="product-stage">
      {image ? <img src={image} alt={name} /> : <div className="image-placeholder"><ImageSquare size={32} weight="duotone" aria-hidden /><span>No image</span></div>}
      {!editorial && <span className="volume-label">{volume}</span>}
      {onContext && <Button className="product-context" variant="secondary" size="compact" onClick={onContext}>Details</Button>}
    </div>
    {editorial ? <div className="product-content product-content-editorial">
      <p className="product-subtitle">HSI Motivational · {volume}</p><h3>{name}</h3>
      <div className="product-price-row"><div className="product-price numeric">{price}</div>
        <span className={'product-stock numeric ' + (archived || status === 'Archived' ? 'product-stock-archived' : stock > 0 ? 'product-stock-available' : 'product-stock-out')}>
          <span aria-hidden className="product-stock-dot" />{archived || status === 'Archived' ? 'Archived' : stock > 0 ? <><AnimatedNumber value={stock} /> available</> : 'Out of stock'}
        </span>
      </div>
      <dl className="product-details"><div><dt>Average cost</dt><dd>{cost}</dd></div><div><dt>Unit margin</dt><dd>{margin}</dd></div></dl>
    </div> : <div className="product-content"><p className="help">HSI Motivational Perfumes</p><h3>{name}</h3>
      <div className="product-price numeric">{price}</div>
      <div className="spread"><StatusBadge status={archived ? 'Archived' : status} /><span className="help numeric"><AnimatedNumber value={stock} /> available</span></div>
      <dl className="product-details"><div><dt>Average unit cost</dt><dd>{cost}</dd></div><div><dt>Unit margin</dt><dd>{margin}</dd></div></dl>
    </div>}
    {onManage && <div className="product-footer"><Button variant="ghost" size={editorial ? 'compact' : 'standard'} onClick={onManage}>Manage product <ArrowRight className="directional action-reveal" size={18} /></Button></div>}
  </motion.article>;
}
export function Pagination({ page, total, onChange }: { page: number; total: number; onChange: (page: number) => void }) {
  return <div className="pagination"><span className="muted">Page {page} of {Math.max(1, total)}</span>
    <div className="inline-icon"><Button variant="outline" size="icon" aria-label="First page" disabled={page <= 1} onClick={() => onChange(1)}><ArrowLeft size={17} /></Button>
      <Button variant="outline" size="icon" aria-label="Previous page" disabled={page <= 1} onClick={() => onChange(page - 1)}><CaretLeft size={17} /></Button>
      <Button variant="outline" size="icon" aria-label="Next page" disabled={page >= total} onClick={() => onChange(page + 1)}><CaretRight size={17} /></Button></div>
  </div>;
}

