import { useEffect, useState } from 'react';
import { z } from 'zod';
import { Link, NavLink, useLocation, useParams, useSearchParams } from 'react-router';
import { useQuery } from '@tanstack/react-query';
import { ArrowRight, CalendarBlank, Heart, MoonStars, Sparkle, List } from '@phosphor-icons/react';
import { motion, useReducedMotion } from 'motion/react';
import { BrandLogo } from '../../components/layout/BrandLogo';
import { Skeleton } from '../../components/ui/content';
import { ThemeControl } from '../../app/theme';
import { ease, timing } from '../../components/motion/patterns';
import { request } from '../business/api';
import { catalogParams, catalogSchema, detailSchema, occasions, safeInquiry } from './model';
import { ScentCard, ScentImage, ScentPresentation } from './presentation';
import '../../styles/scents.css';

export function PublicShell({ children }: { children: React.ReactNode }) {
  const { pathname } = useLocation();
  const [menuOpen,setMenuOpen] = useState(false);
  const info = useQuery({ queryKey:['public-guide-info'], queryFn:({signal}) =>
    request('/public/guide-info',z.object({inquiryUrl:z.string().nullable()}),{signal}), staleTime:30_000 });
  const inquiry = safeInquiry(info.data?.inquiryUrl ?? null);
  useEffect(() => { window.scrollTo(0, 0); }, [pathname]);
  return <div className="public-shell">
    <header className="public-header"><div className="public-header-inner">
      <Link className="public-brand" to="/" aria-label="HSI home"><BrandLogo /><strong>hsi.</strong></Link>
      <nav className="public-nav" aria-label="Public navigation"><NavLink to="/" end>Home</NavLink><NavLink to="/scents">Scents</NavLink></nav>
      {inquiry && <a className="public-header-inquire" href={inquiry} target="_blank" rel="noopener noreferrer">Inquire</a>}
      <ThemeControl />
      <button className="public-menu-toggle" aria-label="Public navigation" aria-expanded={menuOpen} aria-controls="public-mobile-nav"
        onClick={() => setMenuOpen(!menuOpen)}><List size={22} /></button>
    </div></header>
    {menuOpen && <nav id="public-mobile-nav" className="public-mobile-nav" aria-label="Mobile public navigation">
      <NavLink to="/" end onClick={() => setMenuOpen(false)}>Home</NavLink><NavLink to="/scents" onClick={() => setMenuOpen(false)}>Scents</NavLink>
      {inquiry && <a href={inquiry} target="_blank" rel="noopener noreferrer" onClick={() => setMenuOpen(false)}>Inquire</a>}
    </nav>}
    <main className="public-main">{children}</main>
    <footer className="public-footer"><span>HSI Motivational Perfumes</span><Link to="/login">Owner sign in</Link></footer>
  </div>;
}
function useScents(params: URLSearchParams) {
  const query = params.toString();
  return useQuery({ queryKey: ['public-scents', query],
    queryFn: ({ signal }) => request('/public/scents' + (query ? '?' + query : ''), catalogSchema, { signal }),
    staleTime: 30_000 });
}
function State({ loading, error, retry, empty, detail }: { loading?: boolean; error?: boolean; retry?: () => void; empty?: string; detail?: boolean }) {
  if (loading) return <div role="status" aria-label="Loading scents">
    {detail ? <div className="scent-detail-grid"><Skeleton className="public-skeleton" />
      <div><Skeleton className="sk-value" /><Skeleton className="sk-line" /><Skeleton className="sk-line" /></div></div>
      : <div className="scent-grid">{Array.from({length:4},(_,i) => <div className="scent-card" key={i}>
        <Skeleton className="public-skeleton" /><div className="scent-card-body"><Skeleton className="sk-value" /><Skeleton className="sk-line" /></div>
      </div>)}</div>}</div>;
  if (error) return <div className="public-state" role="alert">Unable to load scents. <button onClick={retry}>Try again</button></div>;
  return <div className="public-state">{empty ?? 'No scents found.'}</div>;
}
export function PublicHome() {
  const featured = useScents(new URLSearchParams({ featured: 'true', limit: '4' }));
  const all = useScents(new URLSearchParams({ limit: '8' }));
  const hero = featured.data?.items[0] ?? all.data?.items[0];
  const picks = featured.data?.items ?? [];
  const reduced = useReducedMotion();
  const icons = [CalendarBlank, Heart, Sparkle, MoonStars];
  return <>
    <section className="public-hero">
      <motion.div initial={reduced ? false : { opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }}
        transition={{ duration: timing.button, ease }}>
        <p className="public-eyebrow">HSI Motivational Perfumes</p>
        <h1>Find your signature scent.</h1>
        <p className="public-lede">Explore HSI Motivational Perfumes and discover scents for your style, occasion, and weather.</p>
        <Link to="/scents" className="public-primary">Browse Scents <ArrowRight size={19} aria-hidden /></Link>
      </motion.div>
      <motion.div className="hero-visual" initial={reduced ? false : { opacity:0, y:10 }} animate={{ opacity:1, y:0 }}
        transition={{ duration:timing.button, delay:reduced ? 0 : .08, ease }}>{hero ? <><ScentImage src={hero.imageUrl} name={hero.name} eager />
        <Link to={'/scents/' + hero.slug}>{hero.name} · {hero.volumeMl} mL <ArrowRight size={16} /></Link></>
        : featured.isPending || all.isPending ? <div role="status" aria-label="Loading featured scent"><Skeleton className="public-skeleton" /></div>
        : <p className="muted">{all.isError ? 'Scents are temporarily unavailable.' : 'Published scents will appear here.'}</p>}</motion.div>
    </section>
    <section className="public-section"><div className="public-section-heading"><div><p className="public-eyebrow">Curated selection</p><h2>Featured Scents</h2></div>
      <Link to="/scents?featured=true">Explore featured <ArrowRight size={17} /></Link></div>
      {featured.isPending || featured.isError ? <State loading={featured.isPending} error={featured.isError} retry={() => { void featured.refetch(); }} />
        : picks.length ? <div className="scent-grid">{picks.map(s => <ScentCard key={s.slug} scent={s} />)}</div>
        : <State empty="Featured scents will appear here when selected." />}</section>
    <section className="public-section"><div className="public-section-heading"><h2>Browse by Best For</h2></div>
      <div className="occasion-grid">{occasions.map(([slug, label], i) => {
        const Icon = icons[i]; return <Link key={slug} to={'/scents?bestFor=' + slug}><Icon size={22} aria-hidden />{label}<ArrowRight size={17} aria-hidden /></Link>;
      })}</div></section>
    <section className="public-section"><div className="public-section-heading"><h2>All Scents</h2><Link to="/scents">View catalog <ArrowRight size={17} /></Link></div>
      {all.isPending || all.isError ? <State loading={all.isPending} error={all.isError} retry={() => { void all.refetch(); }} />
        : all.data.items.length ? <div className="scent-grid">{all.data.items.map(s => <ScentCard key={s.slug} scent={s} />)}</div>
        : <State empty="No published scents yet." />}</section>
  </>;
}
export function ScentCatalog() {
  const [params, setParams] = useSearchParams();
  const search = params.get('search') ?? '';
  const [debounced, setDebounced] = useState(search);
  useEffect(() => { const timer = window.setTimeout(() => setDebounced(search), 300); return () => window.clearTimeout(timer); }, [search]);
  const bestFor = params.get('bestFor') ?? '';
  const availability = params.get('availability') ?? '';
  const sort = params.get('sort') ?? 'name';
  const page = Number(params.get('page') ?? 1);
  const featured = params.get('featured') === 'true';
  const query = catalogParams({ search: debounced, bestFor, availability, sort, page: String(page) });
  if (featured) query.set('featured', 'true');
  const scents = useScents(query);
  function change(key: string, value: string) {
    const next = new URLSearchParams(params);
    if (value && value !== 'all' && !(key === 'sort' && value === 'name')) next.set(key, value); else next.delete(key);
    if (key !== 'page') next.delete('page');
    setParams(next, { replace: key === 'search' });
  }
  return <>
    <div className="public-page-heading"><p className="public-eyebrow">HSI Scent Guide</p><h1>{featured ? 'Featured Scents' : 'Scent Catalog'}</h1>
      <p className="public-lede">Explore the collection by name, occasion or availability.</p></div>
    <div className="catalog-filters">
      <label>Search scents<input type="search" value={search} maxLength={100} onChange={e => change('search', e.target.value)} placeholder="Perfume name" /></label>
      <label>Best For<select value={bestFor} onChange={e => change('bestFor', e.target.value)}><option value="">All occasions</option>
        {occasions.map(([v,l]) => <option key={v} value={v}>{l}</option>)}</select></label>
      <label>Availability<select value={availability} onChange={e => change('availability', e.target.value)}><option value="">All</option>
        <option value="available">Available</option><option value="out_of_stock">Out of stock</option></select></label>
      <label>Sort<select value={sort} onChange={e => change('sort', e.target.value)}><option value="name">Name A–Z</option>
        <option value="price_asc">Price Low–High</option><option value="price_desc">Price High–Low</option></select></label>
      <button onClick={() => setParams({})}>Clear filters</button>
    </div>
    {scents.isPending || scents.isError ? <State loading={scents.isPending} error={scents.isError} retry={() => { void scents.refetch(); }} />
      : <><p className="catalog-count" role="status">{scents.data.total} scents</p>
        {scents.data.items.length ? <div className="scent-grid">{scents.data.items.map(s => <ScentCard key={s.slug} scent={s} />)}</div>
          : <State empty="No scents match these filters." />}
        <div className="catalog-pagination"><button disabled={page <= 1} onClick={() => change('page', String(page - 1))}>Previous</button>
          <span>Page {page}</span><button disabled={page * 20 >= scents.data.total} onClick={() => change('page', String(page + 1))}>Next</button></div></>}
  </>;
}
export function PublicNotFound() {
  return <div className="public-state"><h1>Scent not found</h1><p>This page is unavailable or has not been published.</p><Link to="/scents">Browse Scents <ArrowRight size={17} /></Link></div>;
}
export function ScentDetail() {
  const { slug = '' } = useParams();
  const reduced = useReducedMotion();
  const query = useQuery({ queryKey: ['public-scent', slug], queryFn: ({ signal }) =>
    request('/public/scents/' + encodeURIComponent(slug), detailSchema, { signal }), retry: false, staleTime: 30_000 });
  if (query.isPending) return <State loading detail />;
  if (query.isError) return query.error instanceof Error && 'status' in query.error && query.error.status === 404
    ? <PublicNotFound /> : <State error retry={() => { void query.refetch(); }} />;
  return <motion.div key={slug} initial={reduced ? false : { opacity:0, y:8 }} animate={{ opacity:1, y:0 }}
    transition={{ duration:timing.component, ease }}>
    <ScentPresentation scent={query.data.scent} />
    <section className="public-section"><h2>About this scent</h2><p className="scent-description">{query.data.scent.description}</p></section>
    {!!query.data.relatedScents.length && <section className="public-section"><h2>Similar Scents</h2>
      <div className="scent-grid">{query.data.relatedScents.map(s => <ScentCard key={s.slug} scent={s} />)}</div></section>}
    <Link className="public-back" to="/scents">Back to catalog</Link>
  </motion.div>;
}
