import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { z } from 'zod';
import { Link, NavLink, useLocation, useNavigationType, useParams, useSearchParams } from 'react-router';
import { useQuery } from '@tanstack/react-query';
import { ArrowRight, CalendarBlank, Heart, MoonStars, Sparkle, List, X, MagnifyingGlass, SlidersHorizontal } from '@phosphor-icons/react';
import { AnimatePresence, motion, useIsPresent, useReducedMotion } from 'motion/react';
import { Dialog } from '@base-ui/react/dialog';
import { BrandLogo } from '../../components/layout/BrandLogo';
import { ThemeControl } from '../../app/theme';
import { ease, timing, indicatorSpring } from '../../components/motion/patterns';
import { request } from '../business/api';
import { catalogParams, catalogSchema, detailSchema, occasionLabel, occasions, safeInquiry, updateCatalogParams } from './model';
import { ScentCardGrid, ScentPresentation } from './presentation';
import { isPublicHeroRoute, useHeroScroll } from './publicNavigation';
import { PublicHeroSkeleton, PublicLoadingTransition, ScentDetailSkeleton, ScentGridSkeleton } from './publicLoading';
import { readCachedImage, type ImageStatus } from './publicImage';
import { profileHeading } from './publicLayout';
import { PageMotion } from '../../components/motion/coordination';
import { usePagePart, usePageReady, type Phase } from '../../components/motion/pageMotion';

const width = 'mx-auto w-full max-w-[1440px] px-5 md:px-8 xl:px-16';
const focus = 'focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus-ring';
const action = `inline-flex min-h-12 items-center justify-center gap-3 rounded-md bg-primary px-6 text-base font-semibold text-primary-foreground transition-colors duration-200 hover:bg-primary-hover ${focus}`;
const heading = 'text-[clamp(1.75rem,3.2vw,2.9rem)] font-semibold leading-[1.12] tracking-[-.045em]';
const textLink = 'inline-flex items-center gap-2 font-semibold text-primary transition-colors hover:text-primary-hover';
const heroTitle = 'mt-4 max-w-[11ch] text-[clamp(2.6rem,6.2vw,6.5rem)] font-semibold leading-[1.01] tracking-[-.055em]';
const heroEyebrow = 'text-xs font-medium uppercase tracking-[.16em] text-[#b9ccd1]';
const heroCopy = 'mt-5 max-w-[39ch] text-base leading-relaxed text-[#d1dbd6] md:text-lg';
const heroAction = action + ' mt-7';

function MobileMenu({children, reduced}: {children:ReactNode; reduced:boolean|null}) {
  const present = useIsPresent();
  return <motion.nav id="public-mobile-nav" aria-label="Mobile public navigation" inert={!present}
    initial={reduced ? false : {opacity:0,y:-4}} animate={{opacity:1,y:0}} exit={{opacity:0}}
    transition={{duration:reduced ? 0 : timing.dropdown,ease}}
    className={`absolute inset-x-0 top-full grid gap-1 border-t border-border bg-sidebar py-3 text-foreground md:hidden ${width}`}>{children}</motion.nav>;
}
function FilterDisclosure({children, reduced}: {children:ReactNode; reduced:boolean|null}) {
  const present = useIsPresent();
  return <motion.div id="discovery-filters" inert={!present}
    initial={reduced ? false : {opacity:0,y:-4}} animate={{opacity:1,y:0}} exit={{opacity:0}}
    transition={{duration:reduced ? 0 : timing.dropdown,ease}}
    className="absolute top-full right-0 z-20 mt-2 grid w-64 max-w-[calc(100vw-2rem)] gap-4 rounded-xl border border-border bg-surface-floating p-4 shadow-lg">{children}</motion.div>;
}
function ActiveFilter({label, onRemove, reduced}: {label:string; onRemove:()=>void; reduced:boolean|null}) {
  const present = useIsPresent();
  return <motion.button type="button" aria-label={'Remove filter ' + label} onClick={onRemove}
    inert={!present} disabled={!present} initial={reduced ? false : {opacity:.8}}
    animate={{opacity:1}} exit={{opacity:0}} transition={{duration:reduced ? 0 : timing.button,ease}}
    className={`inline-flex min-h-9 items-center gap-2 rounded-md border border-border-strong px-2.5 text-sm transition-colors hover:border-primary motion-reduce:transition-none ${focus}`}>
    {label}<X size={14} aria-hidden /></motion.button>;
}
export function PublicShell({ children }: { children: ReactNode }) {
  const { pathname } = useLocation();
  const navigation = useNavigationType();
  const previousPath = useRef<string | null>(null);
  useLayoutEffect(() => {
    if (previousPath.current !== pathname && navigation !== 'POP') window.scrollTo(0, 0);
    previousPath.current = pathname;
  }, [pathname, navigation]);
  const hasHero = isPublicHeroRoute(pathname);
  const scrolled = useHeroScroll(hasHero, pathname);
  const [menuOpen,setMenuOpen] = useState(false);
  const reduced = useReducedMotion();
  const header = useRef<HTMLElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
  const info = useQuery({ queryKey:['public-guide-info'], queryFn:({signal}) =>
    request('/public/guide-info',z.object({inquiryUrl:z.string().nullable()}),{signal}), staleTime:30_000 });
  const inquiry = safeInquiry(info.data?.inquiryUrl ?? null);
  const transparent = hasHero && !scrolled && !menuOpen;
  useEffect(() => {
    if (!menuOpen) return;
    function close(event: PointerEvent) {
      if (!header.current?.contains(event.target as Node)) setMenuOpen(false);
    }
    function key(event: KeyboardEvent) {
      if (event.key === 'Escape') { setMenuOpen(false); toggle.current?.focus(); }
    }
    function history() { setMenuOpen(false); }
    document.addEventListener('pointerdown', close);
    document.addEventListener('keydown', key);
    window.addEventListener('popstate', history);
    return () => {
      document.removeEventListener('pointerdown', close); document.removeEventListener('keydown', key);
      window.removeEventListener('popstate', history);
    };
  }, [menuOpen]);
  const brand = (onPhoto = false) => <><span className="grid size-10 shrink-0 place-items-center overflow-hidden rounded-full bg-[#080909] md:size-12" aria-hidden>
    <BrandLogo style={{width:'100%',height:'100%',transform:'scale(1.48)'}} /></span>
    <strong className="text-[1.65rem] font-semibold leading-none tracking-[-.06em] md:text-[2rem]">hsi<span className={onPhoto ? 'text-[#a8d4e8]' : 'text-primary'}>.</span></strong></>;
  function navLink(to: string, label: string, end = false) {
    return <NavLink to={to} end={end} onClick={() => setMenuOpen(false)}
      className={`relative inline-flex min-h-11 items-center px-2 font-medium transition-opacity hover:opacity-80 ${focus}`}>
      {({isActive}) => <>{label}{isActive && <motion.span aria-hidden className="absolute inset-x-2 bottom-0 h-0.5 rounded-full bg-primary"
        layoutId="public-nav-indicator" transition={reduced ? {duration:0} : indicatorSpring} />}</>}
    </NavLink>;
  }
  return <div className="flex min-h-dvh flex-col bg-background text-base leading-relaxed text-foreground">
    <header ref={header} className={`sticky top-0 z-30 border-b transition-[background-color,border-color,color] duration-[var(--t-button)] ease-[var(--ease-out)] motion-reduce:transition-none
      ${hasHero ? 'lg:-mb-[73px]' : ''} ${transparent
        ? `border-transparent ${pathname === '/' ? 'bg-[#080d09]' : 'bg-[#0b0d0f]'} text-white lg:border-transparent lg:bg-transparent`
        : 'border-border bg-sidebar text-foreground'}`}>
      {transparent && <div aria-hidden className="pointer-events-none absolute inset-0 hidden bg-linear-to-b from-black/40 to-transparent lg:block" />}
      <div className={`relative grid h-16 grid-cols-[1fr_auto_auto] items-center gap-2 md:h-[72px] md:grid-cols-[1fr_auto_1fr] ${width}`}>
        <Link to="/" aria-label="HSI home" onClick={() => setMenuOpen(false)} className={`inline-flex w-fit items-center gap-2.5 ${focus}`}>{brand(transparent)}</Link>
        <nav aria-label="Public navigation" className="hidden items-center gap-6 md:flex">{navLink('/', 'Home', true)}{navLink('/scents', 'Scents')}</nav>
        <div className="flex items-center justify-end gap-3">
          <div className={transparent ? '[&_.theme-icon]:text-white!' : ''}><ThemeControl /></div>
          {inquiry && <a className={`hidden min-h-10 items-center gap-2 rounded-lg border border-current/25 px-3 font-medium md:inline-flex ${focus}`}
            href={inquiry} target="_blank" rel="noopener noreferrer">Inquire <ArrowRight size={16} aria-hidden /></a>}
        </div>
        <button type="button" ref={toggle} aria-label={menuOpen ? 'Close navigation' : 'Open navigation'}
          aria-expanded={menuOpen} aria-controls="public-mobile-nav" onClick={() => setMenuOpen(!menuOpen)}
          className={`grid size-11 place-items-center rounded-lg md:hidden ${focus}`}>{menuOpen ? <X size={22} /> : <List size={22} />}</button>
      </div>
      <AnimatePresence initial={false}>{menuOpen && <MobileMenu reduced={reduced}>
        <NavLink to="/" end onClick={() => setMenuOpen(false)}
          className={({isActive}) => 'min-h-11 rounded-lg px-3 py-2.5 ' + (isActive ? 'bg-accent text-accent-foreground' : 'text-secondary-foreground')}>Home</NavLink>
        <NavLink to="/scents" onClick={() => setMenuOpen(false)}
          className={({isActive}) => 'min-h-11 rounded-lg px-3 py-2.5 ' + (isActive ? 'bg-accent text-accent-foreground' : 'text-secondary-foreground')}>Scents</NavLink>
        {inquiry && <a href={inquiry} target="_blank" rel="noopener noreferrer" onClick={() => setMenuOpen(false)} className="min-h-11 px-3 py-2.5">Inquire</a>}
      </MobileMenu>}</AnimatePresence>
    </header>
    <main className={`flex-1 pb-12 md:pb-20 ${hasHero ? '' : width}`}><PageMotion key={pathname}>{children}</PageMotion></main>
    <footer className="border-t border-border-strong bg-sidebar">
      <div className={`${width} grid gap-8 py-10 md:grid-cols-[2fr_1fr] md:py-16`}>
        <div className="space-y-3"><Link to="/" aria-label="HSI home" className={`inline-flex items-center gap-2.5 ${focus}`}>{brand()}</Link>
          <p className="text-lg font-semibold">HSI Motivational Perfumes</p>
          <p className="max-w-md text-base leading-relaxed text-secondary-foreground">Discover HSI fragrances for everyday wear and special occasions.</p></div>
        <nav aria-label="Footer navigation" className="flex flex-col items-start gap-3 text-secondary-foreground">
          <h2 className="text-lg font-semibold text-foreground">Explore</h2>
          <Link className={"transition-colors hover:text-primary motion-reduce:transition-none " + focus} to="/">Home</Link><Link className={"transition-colors hover:text-primary motion-reduce:transition-none " + focus} to="/scents">Fragrance Collection</Link>
        </nav>
      </div>
      <div className={`${width} flex flex-wrap justify-between gap-2 border-t border-border py-5 text-sm text-secondary-foreground`}>
        <span>HSI Motivational Perfumes</span><span>© {new Date().getFullYear()}</span>
      </div>
    </footer>
  </div>;
}

function useScents(params: URLSearchParams, preserve = false) {
  const query = params.toString();
  return useQuery({queryKey:['public-scents',query],
    queryFn:({signal}) => request('/public/scents' + (query ? '?' + query : ''),catalogSchema,{signal}),
    staleTime:30_000, placeholderData:preserve ? previous => previous : undefined});
}
function State({error,retry,empty}: {error?:boolean; retry?:()=>void; empty?:string}) {
  return <PublicMessage error={error}>
    {error ? <>Unable to load scents. <button type="button" onClick={retry} className="font-semibold text-primary">Try again</button></> : empty ?? 'No scents found.'}
  </PublicMessage>;
}
function PublicMessage({children, error = false}: {children:ReactNode; error?:boolean}) {
  const part = usePagePart('heading');
  return <div {...part} role={error ? 'alert' : undefined} className="py-12 text-center text-secondary-foreground">{children}</div>;
}

function HeroArtwork({src, collection}: {src:string; collection:boolean}) {
  const [status, setStatus] = useState<ImageStatus>('loading');
  return <div className="relative aspect-[1672/941] w-full lg:absolute lg:inset-0 lg:aspect-auto lg:h-full">
    {status === 'loading' && <PublicHeroSkeleton />}
    {status !== 'error' && <img ref={node => { const cached = readCachedImage(node); if (cached) setStatus(cached); }} src={src}
      alt={collection ? 'HSI Motivational perfume on a graphite background' : 'HSI Motivational perfume on forest moss'}
      width={1672} height={941} fetchPriority="high" loading="eager" onLoad={() => setStatus('ready')} onError={() => setStatus('error')}
      className={'absolute inset-0 h-full w-full object-cover object-center transition-opacity duration-[var(--t-card)] motion-reduce:transition-none ' +
        (status === 'ready' ? 'opacity-100 ' : 'opacity-0 ') + (collection ? 'min-[1921px]:lg:object-contain' : '')} />}
  </div>;
}

export function PublicHero({asset, variant = 'home', featured = false}: {
  asset?:string|null; variant?:'home'|'collection'; featured?:boolean;
}) {
  const eyebrow = usePagePart('heading');
  const title = usePagePart('toolbar');
  const copy = usePagePart('card', 0);
  const actionPart = usePagePart('card', 1);
  const collection = variant === 'collection';
  const image = asset === undefined ? collection ? '/scents-collection-available.png' : '/hsi-forest-hero.webp' : asset;
  return <section className={`relative isolate overflow-hidden text-white ${collection ? 'bg-[#0b0d0f]' : 'bg-[#080d09]'}`}>
    {image && <HeroArtwork key={image} src={image} collection={collection} />}
    <div className={`relative flex items-center py-8 ${collection
      ? 'lg:min-h-[clamp(500px,48vw,920px)] lg:py-16'
      : 'lg:min-h-[clamp(540px,50vw,1000px)] lg:py-24'}`}>
      <div className={width}>
        <div className="max-w-[560px]">
          <p {...eyebrow} className={heroEyebrow}>
            {collection ? 'HSI Fragrance Collection' : 'HSI Motivational Perfumes'}</p>
          <h1 {...title} className={heroTitle}>
            {collection ? featured ? 'Featured Scents' : 'Explore the Collection' : 'Find your signature scent.'}</h1>
          <p {...copy} className={heroCopy}>
            {collection ? 'Discover HSI fragrances for your mood, style, and occasion.'
              : 'Explore HSI Motivational Perfumes and discover scents for your style, occasion, and weather.'}
          </p>
          <div {...actionPart}>
          {collection
            ? <a href="#collection-results" className={heroAction}>Browse Collection <ArrowRight size={19} aria-hidden /></a>
            : <Link to="/scents" className={heroAction}>Browse Scents <ArrowRight size={19} aria-hidden /></Link>}
          </div>
        </div>
      </div>
    </div>
  </section>;
}

function SectionTitle({title, description, link, phase = 'heading'}: {title:string; description?:string; link?:{to:string; label:string}; phase?:Phase}) {
  const part = usePagePart(phase);
  return <div {...part} className="mb-7 flex flex-wrap items-end justify-between gap-4 md:mb-10">
    <div><h2 className={heading}>{title}</h2>
      {description && <p className="mt-3 max-w-[60ch] text-base leading-relaxed text-secondary-foreground md:text-lg">{description}</p>}</div>
    {link && <Link className={textLink + ' ' + focus} to={link.to}>{link.label} <ArrowRight size={18} aria-hidden /></Link>}
  </div>;
}

export function PublicHome() {
  usePageReady(true);
  const occasionPart = usePagePart('recent');
  const featured = useScents(new URLSearchParams({featured:'true',limit:'4'}));
  const all = useScents(new URLSearchParams({limit:'8'}));
  const picks = featured.data?.items ?? [];
  const additional = (all.data?.items ?? []).filter(s => !picks.some(p => p.slug === s.slug)).slice(0,4);
  const icons = [CalendarBlank,Heart,Sparkle,MoonStars];
  const descriptions = ['Fragrances for daily routines.','Scents for a more intimate setting.',
    'Fragrances for special occasions.','Scents for after-dark wear.'];
  return <>
    <PublicHero />
    <section className={width + ' py-14 md:py-20 xl:py-24'}>
      <SectionTitle phase="toolbar" title="Featured Fragrances" description="Explore a selection of HSI fragrances for different moods and occasions."
        link={{to:'/scents?featured=true',label:'Explore Featured'}} />
      <PublicLoadingTransition loading={!featured.data && featured.isPending} placeholder={<ScentGridSkeleton />}>
        {!featured.data && featured.isError ? <State error retry={() => {void featured.refetch();}} />
          : picks.length ? <ScentCardGrid scents={picks} featured /> : <State empty="Featured scents will appear here when selected." />}
      </PublicLoadingTransition>
    </section>
    <section className="border-y border-border bg-surface">
      <div className={width + ' py-14 md:py-20 xl:py-24'}>
        <SectionTitle phase="secondary" title="Find a scent for the moment" description="Browse the collection by occasion." />
        <div {...occasionPart} className="grid gap-x-8 gap-y-5 sm:grid-cols-2 lg:grid-cols-4">{occasions.map(([slug,label],i) => {
          const Icon = icons[i]; return <Link key={slug} to={'/scents?bestFor=' + slug}
            className={'group flex flex-col items-start border-t border-border-strong py-5 transition-colors hover:border-primary ' + focus}>
            <Icon size={27} className="mb-5 text-primary transition-transform duration-[var(--t-icon)] motion-safe:group-hover:translate-x-0.5 motion-reduce:transform-none" aria-hidden />
            <span className="flex w-full items-center justify-between gap-2 text-xl font-semibold tracking-tight">{label}
              <ArrowRight size={18} className="text-secondary-foreground transition-transform motion-safe:group-hover:translate-x-1 motion-reduce:transform-none" aria-hidden /></span>
            <span className="mt-2 text-sm leading-relaxed text-secondary-foreground">{descriptions[i]}</span>
          </Link>;
        })}</div>
      </div>
    </section>
    <section className={width + ' py-14 md:py-20 xl:py-24'}>
      <SectionTitle phase="recent" title="Explore the Collection" link={{to:'/scents',label:'View Full Collection'}} />
      <PublicLoadingTransition loading={!all.data && all.isPending} placeholder={<ScentGridSkeleton />}>
        {!all.data && all.isError ? <State error retry={() => {void all.refetch();}} />
          : additional.length ? <ScentCardGrid scents={additional} /> : <State empty={all.data?.items.length ? 'View more fragrances in the collection.' : 'No published scents yet.'} />}
      </PublicLoadingTransition>
    </section>
  </>;
}

export function ScentCatalog() {
  usePageReady(true);
  const toolbarPart = usePagePart('toolbar');
  const resultPart = usePagePart('secondary');
  const controlsPart = usePagePart('card', 0);
  const [params,setParams] = useSearchParams();
  const [filtersOpen,setFiltersOpen] = useState(false);
  const [mobileFiltersOpen,setMobileFiltersOpen] = useState(false);
  const reduced = useReducedMotion();
  const panel = useRef<HTMLDivElement>(null);
  const filterButton = useRef<HTMLButtonElement>(null);
  const search = params.get('search') ?? '';
  const [debounced,setDebounced] = useState(search);
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(search),300);
    return () => window.clearTimeout(timer);
  }, [search]);
  useEffect(() => {
    if (!filtersOpen) return;
    function outside(event: PointerEvent) { if (!panel.current?.contains(event.target as Node)) setFiltersOpen(false); }
    function escape(event: KeyboardEvent) {
      if (event.key === 'Escape') { setFiltersOpen(false); filterButton.current?.focus(); }
    }
    document.addEventListener('pointerdown',outside);
    document.addEventListener('keydown',escape);
    return () => { document.removeEventListener('pointerdown',outside); document.removeEventListener('keydown',escape); };
  }, [filtersOpen]);
  const bestFor = params.get('bestFor') ?? '';
  const availability = params.get('availability') ?? '';
  const sort = params.get('sort') ?? 'name';
  const page = Number(params.get('page') ?? 1);
  const featured = params.get('featured') === 'true';
  const activeFilters = [
    ...(bestFor ? [{key:'bestFor',label:occasionLabel(bestFor)}] : []),
    ...(availability ? [{key:'availability',label:availability === 'available' ? 'Available' : 'Out of stock'}] : []),
    ...(sort !== 'name' ? [{key:'sort',label:sort === 'price_asc' ? 'Price Low–High' : 'Price High–Low'}] : []),
    ...(featured ? [{key:'featured',label:'Featured'}] : []),
  ];
  const query = catalogParams({search:debounced,bestFor,availability,sort,page:String(page)});
  if (featured) query.set('featured','true');
  const scents = useScents(query,true);
  function change(key:string,value:string) {
    setParams(updateCatalogParams(params,key,value),{replace:key === 'search'});
  }
  const control = `min-h-11 rounded-lg border border-border-strong bg-surface px-3 text-foreground ${focus}`;
  return <>
    <PublicHero variant="collection" featured={featured} />
    <section id="collection-results" className={`${width} scroll-mt-20 py-10 md:py-14`}>
      <div {...toolbarPart} className="grid gap-5">
        <h2 className={heading}>Fragrances</h2>
        <div className="flex w-full flex-wrap items-center gap-3">
          <div className="relative w-full min-w-0 md:max-w-sm">
            <MagnifyingGlass size={19} aria-hidden className="pointer-events-none absolute top-3.5 left-3 text-secondary-foreground" />
            <label className="sr-only" htmlFor="scent-search">Search scents</label>
            <input id="scent-search" type="search" value={search} maxLength={100} placeholder="Search fragrances"
              onChange={e => change('search',e.target.value)} className={`${control} w-full pr-10 pl-10 [&::-webkit-search-cancel-button]:hidden`} />
            {search && <button type="button" aria-label="Clear search" onClick={() => change('search','')}
              className="absolute top-0 right-0 grid size-11 place-items-center text-secondary-foreground"><X size={16} /></button>}
          </div>
          <Dialog.Root open={mobileFiltersOpen} onOpenChange={setMobileFiltersOpen}>
            <Dialog.Trigger className={`${control} inline-flex items-center gap-2 font-medium md:hidden`}>
              <SlidersHorizontal size={18} aria-hidden /> Filters
            </Dialog.Trigger>
            <Dialog.Portal>
              <Dialog.Backdrop className="fixed inset-0 z-40 bg-black/55 transition-opacity duration-[var(--t-dropdown)] data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 motion-reduce:transition-none" />
              <Dialog.Popup className="fixed inset-x-0 bottom-0 z-50 grid max-h-[85dvh] gap-5 overflow-y-auto rounded-t-2xl border border-border bg-surface-floating p-5 pb-[max(1.25rem,env(safe-area-inset-bottom))] text-foreground shadow-xl transition-[translate,opacity] duration-[var(--t-dropdown)] ease-[var(--ease-out)] data-[starting-style]:translate-y-4 data-[starting-style]:opacity-0 data-[ending-style]:translate-y-4 data-[ending-style]:opacity-0 motion-reduce:transition-none">
                <div className="flex items-center justify-between"><Dialog.Title className="text-2xl font-semibold">Filter fragrances</Dialog.Title>
                  <Dialog.Close aria-label="Close filters" className={control}><X size={20} /></Dialog.Close></div>
                <label className="grid gap-2 text-sm font-medium">Best For
                  <select className={control} value={bestFor} onChange={e => change('bestFor',e.target.value)}>
                    <option value="">All Scents</option>{occasions.map(([v,l]) => <option key={v} value={v}>{l}</option>)}
                  </select></label>
                <label className="grid gap-2 text-sm font-medium">Availability
                  <select className={control} value={availability} onChange={e => change('availability',e.target.value)}>
                    <option value="">All</option><option value="available">Available</option><option value="out_of_stock">Out of stock</option>
                  </select></label>
                <label className="grid gap-2 text-sm font-medium">Sort
                  <select className={control} value={sort} onChange={e => change('sort',e.target.value)}>
                    <option value="name">Name A–Z</option><option value="price_asc">Price Low–High</option><option value="price_desc">Price High–Low</option>
                  </select></label>
                {featured && <label className="flex items-center gap-2"><input type="checkbox" checked onChange={() => change('featured','')} /> Featured only</label>}
                <div className="flex items-center justify-between">
                  <button type="button" className={textLink} onClick={() => setParams({})}>Clear filters</button>
                  <Dialog.Close className={action}>Show results</Dialog.Close>
                </div>
              </Dialog.Popup>
            </Dialog.Portal>
          </Dialog.Root>
          <div ref={panel} className="relative hidden md:block">
            <button type="button" ref={filterButton} aria-expanded={filtersOpen} aria-controls="discovery-filters"
              onClick={() => setFiltersOpen(!filtersOpen)} className={`${control} inline-flex items-center gap-2 font-medium`}>
              <SlidersHorizontal size={18} aria-hidden /> Filters
            </button>
            <AnimatePresence initial={false}>{filtersOpen && <FilterDisclosure reduced={reduced}>
              <label className="grid gap-1.5 text-sm font-medium">Availability
                <select className={control} value={availability} onChange={e => change('availability',e.target.value)}>
                  <option value="">All</option><option value="available">Available</option><option value="out_of_stock">Out of stock</option>
                </select></label>
              {featured && <label className="flex items-center gap-2 text-sm"><input type="checkbox" checked onChange={() => change('featured','')} /> Featured only</label>}
              <button type="button" onClick={() => {setParams({}); setFiltersOpen(false); filterButton.current?.focus();}}
                className={`${textLink} ${focus}`}>Clear filters</button>
              <button type="button" onClick={() => {setFiltersOpen(false); filterButton.current?.focus();}} className={action}>Done</button>
            </FilterDisclosure>}</AnimatePresence>
          </div>
          <label className="hidden items-center gap-2 text-sm text-secondary-foreground md:flex">Sort
            <select className={control} value={sort} onChange={e => change('sort',e.target.value)}>
              <option value="name">Name A–Z</option><option value="price_asc">Price Low–High</option><option value="price_desc">Price High–Low</option>
            </select></label>
        </div>
      </div>
      <div {...controlsPart} aria-label="Browse by occasion" className="mt-6 hidden flex-wrap gap-5 border-b border-border md:flex">
        {[['','All Scents'],...occasions].map(([value,label]) =>
          <button key={value} type="button" aria-pressed={bestFor === value} onClick={() => change('bestFor',value)}
            className={`min-h-11 border-b-2 px-1 font-medium transition-colors ${focus} ${bestFor === value
              ? 'border-primary text-foreground' : 'border-transparent text-secondary-foreground hover:text-foreground'}`}>{label}</button>)}
      </div>
      <div aria-label="Active filters" className={(activeFilters.length ? 'mt-4 ' : '') + 'flex flex-wrap items-center gap-2'}>
        <AnimatePresence initial={false}>{activeFilters.map(filter => <ActiveFilter key={filter.key} label={filter.label}
          reduced={reduced} onRemove={() => change(filter.key,'')} />)}</AnimatePresence>
        {activeFilters.length > 1 && <button type="button" onClick={() => setParams({})} className={`${textLink} px-2 text-sm`}>Clear all</button>}
      </div>
      <PublicLoadingTransition loading={!scents.data && scents.isPending} placeholder={<ScentGridSkeleton />}>
      {scents.isError && !scents.data ? <State error retry={() => {void scents.refetch();}} />
        : scents.data && <>
          <p {...resultPart} role="status" className="mt-6 mb-5 text-sm font-medium text-secondary-foreground">{scents.data.total} fragrances
            {scents.isPlaceholderData ? ' · Showing previous results while updating…' : scents.isFetching || search !== debounced ? ' · Updating…' : ''}</p>
          {scents.isError && <State error retry={() => {void scents.refetch();}} />}
          {scents.data.items.length ? <ScentCardGrid scents={scents.data.items} collectionUrl={'/scents' + (params.size ? '?' + params.toString() : '')} /> :
            <div {...resultPart} className="py-12 text-center"><h3 className="text-2xl font-semibold">No fragrances found</h3>
              <p className="my-3 text-secondary-foreground">Try another search or clear your filters.</p>
              <button type="button" className={action} onClick={() => setParams({})}>Clear filters</button></div>}
          {scents.data.total > 20 && <div {...controlsPart} className="mt-8 flex items-center justify-center gap-4">
            <button type="button" className={control} disabled={page <= 1} onClick={() => change('page',String(page - 1))}>Previous</button>
            <span>Page {page}</span><button type="button" className={control} disabled={page * 20 >= scents.data.total}
              onClick={() => change('page',String(page + 1))}>Next</button></div>}
        </>}
      </PublicLoadingTransition>
    </section>
  </>;
}

export function PublicNotFound() {
  usePageReady(true);
  const part = usePagePart('heading');
  return <div {...part} className="px-4 py-20 text-center"><h1 className={heading}>Scent not found</h1>
    <p className="my-4 text-secondary-foreground">This page is unavailable or has not been published.</p>
    <Link to="/scents" className={action}>Browse Scents <ArrowRight size={18} aria-hidden /></Link></div>;
}
export function ScentDetail() {
  const {slug = ''} = useParams();
  const location = useLocation();
  const returnTo = typeof location.state?.collectionUrl === 'string' && /^\/scents(?:\?|$)/.test(location.state.collectionUrl)
    ? location.state.collectionUrl : '/scents';
  const query = useQuery({queryKey:['public-scent',slug],queryFn:({signal}) =>
    request('/public/scents/' + encodeURIComponent(slug),detailSchema,{signal}),retry:false,staleTime:30_000});
  usePageReady(!query.isPending);
  const breadcrumbPart = usePagePart('heading');
  const aboutPart = usePagePart('secondary');
  const relatedPart = usePagePart('recent');
  const loading = !query.data && query.isPending;
  const missing = query.isError && query.error instanceof Error && 'status' in query.error && query.error.status === 404;
  let content: ReactNode;
  if (missing) content = <PublicNotFound />;
  else if (!query.data) content = <State error retry={() => {void query.refetch();}} />;
  else {
    const data = query.data;
    content = <div>
    <nav {...breadcrumbPart} aria-label="Breadcrumb" className="mt-6 flex flex-wrap items-center gap-2 text-sm text-secondary-foreground">
      <Link to="/" className={focus}>Home</Link><span aria-hidden>/</span><Link to={returnTo} aria-label="Back to Collection" className={focus}>Scents</Link>
      <span aria-hidden>/</span><span aria-current="page" className="text-foreground">{data.scent.name}</span>
    </nav>
    <ScentPresentation scent={data.scent} />
    <section {...aboutPart} className="mt-12 max-w-[65ch]"><h2 className={profileHeading}>About This Fragrance</h2>
      <p className="mt-4 whitespace-pre-line text-base leading-8 text-secondary-foreground">{data.scent.description}</p></section>
    {!!data.relatedScents.length && <section className="mt-16"><h2 {...relatedPart} className={`${heading} mb-6`}>Similar Fragrances</h2>
      <ScentCardGrid scents={data.relatedScents} /></section>}
    </div>;
  }
  return <PublicLoadingTransition loading={loading} placeholder={<ScentDetailSkeleton />}>{content}</PublicLoadingTransition>;
}
