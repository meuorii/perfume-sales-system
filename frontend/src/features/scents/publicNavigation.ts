import { useLayoutEffect, useRef, useState } from 'react';

export const isHeroScrolled = (scrollY: number) => scrollY > 32;
export const isPublicHeroRoute = (pathname: string) => pathname === '/' || /^\/scents\/?$/.test(pathname);

/** Update only when crossing the header threshold, including history restoration. */
export function useHeroScroll(enabled: boolean, route: string) {
  const [scrolled, setScrolled] = useState(() => typeof window !== 'undefined' && isHeroScrolled(window.scrollY));
  const last = useRef(scrolled);
  useLayoutEffect(() => {
    if (!enabled) return;
    const update = () => {
      const next = isHeroScrolled(window.scrollY);
      if (next !== last.current) { last.current = next; setScrolled(next); }
    };
    update();
    window.addEventListener('scroll', update, { passive:true });
    window.addEventListener('pageshow', update);
    return () => { window.removeEventListener('scroll', update); window.removeEventListener('pageshow', update); };
  }, [enabled, route]);
  return scrolled;
}
