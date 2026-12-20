import { isValidElement, useEffect, useId, useLayoutEffect, useRef, type ReactNode } from 'react';
import { AnimatePresence, motion, useAnimationControls, useIsPresent, useMotionValue, useReducedMotion, useSpring, useTransform } from 'motion/react';
import { shouldRevealContent } from './lifecycle';
import { PagePart } from './coordination';
import { usePageMotion } from './pageMotion';

export const timing = {
  icon: .15, button: .18, press: .12, input: .15, card: .25, spotlight: .25,
  indicator: .25, dropdown: .18, dialog: .28, dialogExit: .18, toast: .2,
  sidebar: .3, heading: .45, component: .4, blur: .45, number: .35,
  receipt: .5, progress: .6, chart: .65, stagger: .06, staggerMax: .48, theme: .2,
};
export const ease = [.22, 1, .36, 1] as const;
export const structuralSpring = { type: 'spring', visualDuration: .3, bounce: 0 } as const;
export const indicatorSpring = { type: 'spring', visualDuration: .25, bounce: 0 } as const;

export function HeadingReveal({ children, blur = false }: { children: ReactNode; blur?: boolean }) {
  const reduced = useReducedMotion();
  return <div className="heading-mask"><motion.div
    initial={reduced ? false : { y: 12, opacity: 0, filter: blur ? 'blur(4px)' : 'blur(0px)' }}
    animate={{ y: 0, opacity: 1, filter: 'blur(0px)' }}
    transition={{ duration: timing.heading, ease }}>{children}</motion.div></div>;
}

export function StaggerGroup({ children, ready = true }: { children: ReactNode[]; ready?: boolean }) {
  return <>{children.map((child, i) => <StaggerItem key={isValidElement(child) && child.key != null ? child.key : i} ready={ready} index={i}>{child}</StaggerItem>)}</>;
}
function StaggerItem({ children, ready, index }: { children: ReactNode; ready: boolean; index: number }) {
  const reduced = useReducedMotion();
  const controls = useAnimationControls();
  const entered = useRef(false);
  useEffect(() => {
    if (!ready || entered.current) return;
    entered.current = true;
    if (reduced) { controls.set({ opacity: 1, y: 0 }); return; }
    controls.set({ opacity: .75, y: 8 });
    void controls.start({ opacity: 1, y: 0, transition: { type: 'spring', visualDuration: timing.component, bounce: 0, delay: Math.min(index * timing.stagger, timing.staggerMax) } });
  }, [ready, reduced, controls, index]);
  return <motion.div initial={false} animate={controls}>{children}</motion.div>;
}

export function ViewportReveal({ children, phase = 'secondary' }: { children: ReactNode; phase?: 'secondary' | 'recent' }) {
  const reduced = useReducedMotion();
  const page = usePageMotion();
  if (page) return <PagePart phase={phase}>{children}</PagePart>;
  return <motion.div initial={reduced ? false : { opacity: 0, y: 10 }}
    whileInView={{ opacity: 1, y: 0 }} viewport={{ once: true, amount: .05 }}
    transition={{ duration: timing.component, ease }}>{children}</motion.div>;
}

export function AnimatedNumber({ value, format = String }: { value: number; format?: (n: number) => string }) {
  const reduced = useReducedMotion();
  const source = useMotionValue(value);
  const spring = useSpring(source, { duration: timing.number, bounce: 0 });
  const formatRef = useRef(format);
  const display = useRef<HTMLSpanElement>(null);
  const formatted = useTransform(spring, n => formatRef.current(n));
  useLayoutEffect(() => {
    formatRef.current = format;
    if (reduced) { source.jump(value); spring.jump(value); if (display.current) display.current.textContent = format(value); return; }
    if (display.current) display.current.textContent = format(spring.get());
    source.set(value);
  }, [value, reduced, source, spring, format]);
  useEffect(() => formatted.on('change', n => { if (display.current) display.current.textContent = n; }), [formatted]);
  return <span className="numeric"><span className="sr-only">{format(value)}</span><span ref={display} aria-hidden>{format(value)}</span></span>;
}

export function Expansion({ open, children }: { open: boolean; children: ReactNode }) {
  const reduced = useReducedMotion();
  return <AnimatePresence initial={false}>{open && <ExpansionContent reduced={Boolean(reduced)}>{children}</ExpansionContent>}</AnimatePresence>;
}
function ExpansionContent({ children, reduced }: { children: ReactNode; reduced: boolean }) {
  const present = useIsPresent();
  return <motion.div inert={!present}
    initial={reduced ? false : { height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }}
    exit={{ height: 0, opacity: 0 }} transition={{ duration: reduced ? 0 : timing.component, ease }}
    style={{ overflow: 'hidden' }}>{children}</motion.div>;
}

export function CheckDraw() {
  const reduced = useReducedMotion();
  return <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden>
    <motion.path d="M5 12l4.5 4.5L19 7" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"
      initial={reduced ? false : { pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: timing.component }} />
  </svg>;
}

export function DocumentReveal({ children }: { children: ReactNode }) {
  const reduced = useReducedMotion();
  return <motion.div initial={reduced ? false : { clipPath: 'inset(0 0 100% 0)' }}
    animate={{ clipPath: 'inset(0 0 0% 0)' }} transition={{ duration: timing.receipt, ease }}>{children}</motion.div>;
}

export function ContentState({ loading, placeholder, children, reveal = true }: { loading: boolean; placeholder: ReactNode; children: ReactNode; reveal?: boolean }) {
  const reduced = useReducedMotion();
  const wasLoading = useRef(loading);
  const controls = useAnimationControls();
  useEffect(() => {
    if (shouldRevealContent(wasLoading.current, loading, Boolean(reduced), reveal)) {
      controls.set({ opacity: .75 });
      void controls.start({ opacity: 1, transition: { duration: timing.button, ease } });
    } else if (loading || reduced) controls.set({ opacity: 1 });
    wasLoading.current = loading;
  }, [loading, reveal, reduced, controls]);
  return <div className="content-state" aria-busy={loading}>
    <motion.div className="content-state-layer" initial={false} animate={controls}>{loading ? placeholder : children}</motion.div>
  </div>;
}

export function Progress({ value, label, description }: { value: number; label: string; description?: string }) {
  const reduced = useReducedMotion();
  const clamped = Math.min(100, Math.max(0, Number.isFinite(value) ? value : 0));
  const id = useId();
  return <div className="progress-block">
    <div className="spread"><span id={id}>{label}</span><span className="numeric muted">{Math.round(clamped)}%</span></div>
    <div className="progress-track" role="progressbar" aria-labelledby={id} aria-valuenow={clamped} aria-valuemin={0} aria-valuemax={100}>
      <motion.div className="progress-fill" initial={false} animate={{ width: clamped + '%' }}
        transition={{ duration: reduced ? 0 : timing.progress, ease }} />
    </div>
    {description && <p className="help">{description}</p>}
  </div>;
}

