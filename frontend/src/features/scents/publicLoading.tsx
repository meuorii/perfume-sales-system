import { Skeleton } from '../../components/ui/content';
import { publicGridBase, publicGridTracks, profileGrid } from './publicLayout';
import { AnimatePresence, motion, useIsPresent, useReducedMotion } from 'motion/react';
import { ease, timing } from '../../components/motion/patterns';
import type { ReactNode } from 'react';

function SkeletonExit({ children }: { children: ReactNode }) {
  const present = useIsPresent();
  const reduced = useReducedMotion();
  return <motion.div aria-hidden={!present || undefined}
    className={present ? '' : 'pointer-events-none absolute inset-x-0 top-0'}
    exit={{ opacity: 0 }} transition={{ duration: reduced ? 0 : timing.button, ease }}>{children}</motion.div>;
}

/** Keep the outgoing placeholder out of flow while the content enters. */
export function PublicLoadingTransition({ loading, placeholder, children }: {
  loading: boolean; placeholder: ReactNode; children: ReactNode;
}) {
  return <div className="relative"><AnimatePresence initial={false}>
    {loading ? <SkeletonExit key="loading">{placeholder}</SkeletonExit> : <div key="content">{children}</div>}
  </AnimatePresence></div>;
}

export function PublicHeroSkeleton() {
  return <div aria-hidden className="absolute inset-0 bg-[#171c22]">
    <Skeleton className="absolute inset-0 rounded-none! bg-[#171c22]! motion-reduce:animate-none!" />
  </div>;
}

function Line({ className }: { className: string }) {
  return <Skeleton className={'motion-reduce:animate-none! ' + className} />;
}
function ScentCardSkeleton() {
  return <div className="flex min-w-0 flex-col">
    <Line className="aspect-square w-full rounded-xl!" />
    <Line className="mt-4 h-6 w-2/3" />
    <Line className="mt-2 h-4 w-1/3" />
    <Line className="mt-3 h-4 w-full" />
    <Line className="mt-2 h-4 w-4/5" />
    <Line className="mt-3 h-4 w-3/5" />
    <Line className="mt-4 h-5 w-2/5" />
  </div>;
}
export function ScentGridSkeleton() {
  return <div role="status" className={publicGridBase + ' ' + publicGridTracks}>
    <span className="sr-only">Loading fragrances</span>
    <div className="contents" aria-hidden>{Array.from({ length: 4 }, (_, i) => <ScentCardSkeleton key={i} />)}</div>
  </div>;
}
export function ScentDetailSkeleton() {
  return <div role="status">
    <span className="sr-only">Loading fragrance profile</span>
    <div aria-hidden>
      <div className="mt-6 flex gap-2"><Line className="h-4 w-12" /><Line className="h-4 w-16" /><Line className="h-4 w-24" /></div>
      <div className={profileGrid}>
        <Line className="aspect-square w-full rounded-xl!" />
        <div>
          <Line className="h-3 w-28" /><Line className="mt-4 h-10 w-3/4" />
          <div className="mt-4 flex gap-4"><Line className="h-6 w-24" /><Line className="h-5 w-14" /><Line className="h-5 w-20" /></div>
          <Line className="mt-5 h-5 w-full" /><Line className="mt-2 h-5 w-4/5" />
          <Line className="mt-6 h-11 w-44" />
          {['notes', 'occasions', 'weather'].map((item, i) => <div key={item} className="mt-6 border-t border-border pt-5">
            <Line className="h-5 w-32" /><Line className={'mt-3 h-4 ' + (i === 2 ? 'w-full' : 'w-3/5')} />
          </div>)}
        </div>
      </div>
      {['character', 'about'].map(item => <div key={item} className="mt-12">
        <Line className="h-7 w-48" /><Line className="mt-4 h-4 w-3/5" /><Line className="mt-2 h-4 w-2/5" />
      </div>)}
    </div>
  </div>;
}
