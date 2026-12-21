import { ArrowRight, CalendarBlank, Fire, Heart, MoonStars, Sparkle, Snowflake, ImageSquare, ChatCircle } from '@phosphor-icons/react';
import { useState } from 'react';
import { motion, useReducedMotion } from 'motion/react';
import { Link } from 'react-router';
import { ease, timing } from '../../components/motion/patterns';
import { type Scent, occasionLabel, publicPrice, safeInquiry, weatherLabels } from './model';

const occasionIcons: Record<string, typeof CalendarBlank> = {
  everyday:CalendarBlank, 'date-night':Heart, 'formal-events':Sparkle, evening:MoonStars,
};
export function WeatherMeter({ rating, publicView = false }: { rating: number; publicView?: boolean }) {
  const reduced = useReducedMotion();
  const label = weatherLabels[rating - 1] ?? 'Not selected';
  return <div className={publicView ? 'grid gap-2' : 'weather-meter'} role="img" aria-label={'Weather suitability ' + rating + ' of 5, ' + label}>
    <div className={publicView ? 'flex items-center gap-3 text-sm text-secondary-foreground' : 'weather-track'} aria-hidden>
      <span className={publicView ? 'flex items-center gap-1' : 'weather-endpoint'}><Snowflake size={17} /> Cold</span>
      <div className={publicView ? 'relative mx-1 h-0.5 min-w-8 flex-1 bg-border-strong' : 'weather-line'}>
        {[0,1,2,3,4].map(i => <i key={i} className={publicView ? 'absolute top-1/2 size-1 -translate-x-1/2 -translate-y-1/2 rounded-full bg-secondary-foreground' : undefined} style={{ left: i * 25 + '%' }} />)}
        {rating >= 1 && rating <= 5 && <motion.span className={publicView ? 'absolute top-1/2 size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-primary' : 'weather-indicator'}
          initial={false} animate={{ left: (rating - 1) * 25 + '%' }} transition={{ duration: reduced ? 0 : timing.button, ease }} />}
      </div><span className={publicView ? 'flex items-center gap-1' : 'weather-endpoint'}>Hot <Fire size={17} /></span>
    </div><span className={publicView ? 'text-sm font-medium text-secondary-foreground' : 'weather-label'}>{label}</span>
  </div>;
}
export function ScentImage({ src, name, eager = false, publicView = false }: { src: string | null; name: string; eager?: boolean; publicView?: boolean }) {
  return <ImageContent key={src ?? 'empty'} src={src} name={name} eager={eager} publicView={publicView} />;
}
function ImageContent({ src, name, eager, publicView }: { src: string | null; name: string; eager: boolean; publicView: boolean }) {
  const [failed,setFailed] = useState(false);
  return <div className={publicView ? 'grid aspect-square min-w-0 place-items-center overflow-hidden rounded-xl bg-surface-elevated' : 'scent-image'}>{src && !failed
    ? <img src={src} alt={name + ' perfume bottle'} loading={eager ? 'eager' : 'lazy'} decoding="async" onError={() => setFailed(true)}
      className={publicView ? 'h-full min-h-0 w-full object-contain transition-transform duration-200 group-hover:scale-[1.025] motion-reduce:transform-none' : undefined} />
    : <span className={publicView ? 'grid justify-items-center gap-2 text-sm text-secondary-foreground' : 'scent-image-empty'}><ImageSquare size={30} aria-hidden /> Image unavailable</span>}</div>;
}
export function ScentCard({ scent, preview = false, collectionUrl }: { scent: Scent; preview?: boolean; collectionUrl?: string }) {
  const linkState = collectionUrl ? {collectionUrl} : undefined;
  if (!preview) return <article className="flex h-full min-w-0 flex-col">
    <Link to={'/scents/' + scent.slug} state={linkState} aria-label={'View ' + scent.name}
      className="group block rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus-ring">
      <ScentImage src={scent.imageUrl} name={scent.name} publicView />
    </Link>
    <div className="flex flex-1 flex-col pt-4">
      <h3 className="text-[clamp(1.2rem,1.7vw,1.7rem)] font-semibold leading-tight tracking-[-.035em] break-words">
        <Link to={'/scents/' + scent.slug} state={linkState} className="transition-colors hover:text-primary">{scent.name}</Link></h3>
      <p className="mt-2 font-semibold tabular-nums">{publicPrice(scent.sellingPrice)} <span className="text-sm font-normal text-secondary-foreground">· {scent.volumeMl} mL</span></p>
      <p className="mt-3 text-base leading-relaxed text-secondary-foreground">{scent.shortDescription}</p>
      {!!scent.mainNotes.length && <p className="mt-3 text-sm leading-relaxed text-secondary-foreground">{scent.mainNotes.slice(0,3).join(' · ')}</p>}
      <div className="mt-auto flex flex-wrap items-center justify-between gap-2 pt-4 text-sm">
        {scent.availability !== 'available' && <span className="text-secondary-foreground">Out of stock</span>}
        <Link to={'/scents/' + scent.slug} state={linkState} aria-label={'View fragrance ' + scent.name}
          className="group inline-flex min-h-10 items-center gap-2 font-semibold text-primary">
          View fragrance <ArrowRight size={17} aria-hidden className="transition-transform group-hover:translate-x-1 motion-reduce:transform-none" /></Link>
      </div>
    </div>
  </article>;
  return <article className="scent-card">
    <ScentImage src={scent.imageUrl} name={scent.name} />
    <div className="scent-card-body">
      <div><h3>{scent.name}</h3>
        <p className="scent-price"><strong>{publicPrice(scent.sellingPrice)}</strong> <span>· {scent.volumeMl} mL</span></p></div>
      <p className="scent-card-description">{scent.shortDescription}</p>
      <div className="scent-card-notes"><p>{scent.mainNotes.join(' · ')}</p></div>
      <div className="scent-card-context"><span>{scent.bestFor.map(occasionLabel).join(' · ')}</span>
        <span>{weatherLabels[scent.weatherRating - 1]}</span></div>
      <div className="scent-card-end"><span>{scent.availability === 'available' ? 'Available' : 'Out of stock'}</span></div>
    </div>
  </article>;
}
export function ScentCardGrid({ scents, featured = false, collectionUrl }: { scents: Scent[]; featured?: boolean; collectionUrl?: string }) {
  const reduced = useReducedMotion();
  const columns = featured && scents.length === 1 ? 'max-w-sm'
    : featured && scents.length === 3 ? 'lg:grid-cols-3' : 'lg:grid-cols-3 xl:grid-cols-4';
  return <div className={'grid grid-cols-1 gap-x-7 gap-y-10 min-[560px]:grid-cols-2 ' + columns}
    data-count={scents.length}>{scents.map((scent, index) =>
    <motion.div className="h-full min-w-0" key={scent.slug}
      initial={reduced ? false : { opacity:.9, y:4 }} animate={{ opacity:1, y:0 }}
      transition={{ duration:timing.card, delay:reduced ? 0 : Math.min(index, 4) * .035, ease }}>
      <ScentCard scent={scent} collectionUrl={collectionUrl} />
    </motion.div>)}</div>;
}
export function Inquiry({ scent }: { scent: Pick<Scent, 'name' | 'inquiryUrl'> }) {
  const url = safeInquiry(scent.inquiryUrl);
  if (!url) return null;
  return <div className="grid gap-3"><a className="inline-flex min-h-11 w-fit items-center gap-2 rounded-lg bg-primary px-5 font-semibold text-primary-foreground transition-colors hover:bg-primary-hover" href={url} target="_blank" rel="noopener noreferrer">
    <ChatCircle size={20} aria-hidden /> Inquire on Messenger <ArrowRight size={18} aria-hidden /></a>
    <label className="grid max-w-xs gap-1 text-xs text-secondary-foreground">Product name for your message
      <input className="min-h-10 rounded-lg border border-border-strong bg-surface px-3 text-sm text-foreground" value={scent.name} readOnly onFocus={e => e.currentTarget.select()} /></label>
  </div>;
}
export function ScentPresentation({ scent, preview = false }: { scent: Scent; preview?: boolean }) {
  if (!preview) return <div>
    <div className="mt-6 grid items-start gap-8 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)] xl:gap-16">
      <ScentImage src={scent.imageUrl} name={scent.name} eager publicView />
      <div className="min-w-0">
        <p className="text-xs font-medium uppercase tracking-[.15em] text-secondary-foreground">HSI Scent Guide</p>
        <h1 className="mt-3 text-[clamp(2.3rem,4.8vw,4.75rem)] font-semibold leading-[1.04] tracking-[-.05em] break-words">{scent.name}</h1>
        <div className="mt-4 flex flex-wrap items-baseline gap-x-4 gap-y-1">
          <p className="text-2xl font-semibold tabular-nums">{publicPrice(scent.sellingPrice)}</p>
          <span className="text-base text-secondary-foreground">{scent.volumeMl} mL</span>
          <span className="text-sm text-secondary-foreground">{scent.availability === 'available' ? 'Available' : 'Out of stock'}</span>
        </div>
        <p className="mt-5 max-w-[52ch] text-lg leading-relaxed text-secondary-foreground">{scent.shortDescription}</p>
        <div className="mt-6"><Inquiry scent={scent} /></div>
        {!!scent.mainNotes.length && <section className="mt-7 border-t border-border-strong pt-5">
          <h2 className="text-xl font-semibold tracking-tight">Main Notes</h2>
          <ol className="mt-3 flex flex-wrap gap-x-6 gap-y-3">{scent.mainNotes.map((note,i) =>
            <li key={i} className="grid gap-1 font-medium"><span className="text-xs text-secondary-foreground" aria-hidden>{String(i + 1).padStart(2, '0')}</span>{note}</li>)}</ol>
        </section>}
        {!!scent.bestFor.length && <section className="mt-6 border-t border-border pt-5">
          <h2 className="text-xl font-semibold tracking-tight">Best For</h2>
          <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-3 text-secondary-foreground">{scent.bestFor.map(value => {
            const Icon = occasionIcons[value] ?? Sparkle;
            return <li key={value} className="inline-flex items-center gap-2"><Icon size={19} className="text-primary" aria-hidden />{occasionLabel(value)}</li>;
          })}</ul>
        </section>}
        <section className="mt-6 border-t border-border pt-5"><h2 className="mb-3 text-xl font-semibold tracking-tight">Weather Suitability</h2>
          <WeatherMeter rating={scent.weatherRating} publicView /></section>
      </div>
    </div>
    {scent.scentProfile && <section className="mt-14 grid gap-3 border-t border-border-strong pt-7 md:mt-20 md:grid-cols-[1fr_2fr] md:gap-10">
      <h2 className="text-[clamp(1.75rem,3vw,2.75rem)] font-semibold leading-tight tracking-[-.04em]">Scent Character</h2>
      <p className="max-w-[65ch] whitespace-pre-line text-lg leading-relaxed text-secondary-foreground">{scent.scentProfile}</p>
    </section>}
  </div>;
  return <div className={'scent-detail-grid' + (preview ? '' : ' scent-detail-public')}>
    <ScentImage src={scent.imageUrl} name={scent.name} eager />
    <div className="scent-detail-copy">
      <p className="public-eyebrow">HSI Scent Guide{preview ? ' · Preview' : ''}</p>
      <h1>{scent.name}</h1>
      <p className="scent-price">{scent.volumeMl} mL · {publicPrice(scent.sellingPrice)}</p>
      <p className="scent-availability">{scent.availability === 'available' ? 'Available' : 'Out of stock'}</p>
      <p className="scent-intro">{scent.shortDescription}</p>
      {!preview && <Inquiry scent={scent} />}
      <div className="scent-facts">
        <div><span>Scent Profile</span><p>{scent.scentProfile}</p></div>
        <div><span>Main Notes</span><ul className="scent-notes">{scent.mainNotes.map((note,i) => <li key={i}>{note}</li>)}</ul></div>
        <div><span>Best For</span><p>{scent.bestFor.map(occasionLabel).join(' · ')}</p></div>
        <div><span>Weather</span><WeatherMeter rating={scent.weatherRating} /></div>
      </div>
    </div>
  </div>;
}
