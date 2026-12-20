import { useCallback, useState, type ReactNode } from 'react';
import { PageContext, usePageMotion, usePagePart, type Phase } from './pageMotion';

/** One readiness latch per route, inside the persistent application shell. */
export function PageMotion({ children }: { children: ReactNode }) {
  const [ready, setReady] = useState(false);
  const release = useCallback(() => setReady(true), []);
  return <PageContext.Provider value={{ ready, release }}>
    <div className="coordinated-page" aria-busy={!ready}>{!ready && <span className="sr-only" role="status">Loading page</span>}{children}</div>
  </PageContext.Provider>;
}
export function PagePart({ phase, index, children, className = '', placeholder }: {
  phase: Phase; index?: number; children: ReactNode; className?: string; placeholder?: ReactNode;
}) {
  const page = usePageMotion();
  const part = usePagePart(phase, index);
  return <div className={className} {...part}>{page && !page.ready && placeholder !== undefined ? placeholder : children}</div>;
}
export function ToolbarMotion({ children, className = '' }: { children: ReactNode; className?: string }) {
  return <PagePart phase="toolbar" className={className} placeholder={<div className="skeleton toolbar-skeleton" aria-hidden />}>
    {children}
  </PagePart>;
}
