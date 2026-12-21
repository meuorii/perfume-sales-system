import { useEffect, useRef, useState } from 'react';

export const isHeroScrolled = (scrollY: number) => scrollY > 32;

/** Update only when crossing the header threshold, including history restoration. */
export function useHeroScroll(enabled: boolean) {
  const [scrolled, setScrolled] = useState(() => typeof window !== 'undefined' && isHeroScrolled(window.scrollY));
  const last = useRef(scrolled);
  useEffect(() => {
    if (!enabled) return;
    const update = () => {
      const next = isHeroScrolled(window.scrollY);
      if (next !== last.current) { last.current = next; setScrolled(next); }
    };
    update();
    window.addEventListener('scroll', update, { passive:true });
    window.addEventListener('pageshow', update);
    return () => { window.removeEventListener('scroll', update); window.removeEventListener('pageshow', update); };
  }, [enabled]);
  return scrolled;
}
