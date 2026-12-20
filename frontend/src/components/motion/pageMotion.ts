import { createContext, useContext, useLayoutEffect, type CSSProperties } from 'react';
import { entranceDelay } from './lifecycle';

export type Phase = 'heading' | 'toolbar' | 'card' | 'chart' | 'secondary' | 'recent';
export type PageState = { ready: boolean; release: () => void };
export const PageContext = createContext<PageState | null>(null);

export function usePageMotion() { return useContext(PageContext); }
export function usePageReady(essentialReady: boolean) {
  const page = usePageMotion();
  const release = page?.release;
  useLayoutEffect(() => { if (essentialReady) release?.(); }, [essentialReady, release]);
  return page?.ready ?? true;
}
export function usePagePart(phase: Phase, index?: number) {
  const page = usePageMotion();
  const delay = entranceDelay(phase, index);
  return page?.ready ? { 'data-motion-phase': phase, style: phase === 'card' && index === undefined ? undefined : { '--motion-delay': delay + 'ms' } as CSSProperties } : {};
}
