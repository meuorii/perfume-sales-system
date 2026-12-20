import { ArrowRight, Fire, Snowflake, ImageSquare } from '@phosphor-icons/react';
import { useState } from 'react';
import { motion, useReducedMotion } from 'motion/react';
import { Link } from 'react-router';
import { ease, timing } from '../../components/motion/patterns';
import { type Scent, occasionLabel, publicPrice, safeInquiry, weatherLabels } from './model';

export function WeatherMeter({ rating }: { rating: number }) {
  const reduced = useReducedMotion();
  const label = weatherLabels[rating - 1] ?? 'Not selected';
  return <div className="weather-meter" role="img" aria-label={'Weather suitability ' + rating + ' of 5, ' + label}>
    <div className="weather-track" aria-hidden>
      <span className="weather-endpoint"><Snowflake size={17} /> Cold</span><div className="weather-line">
        {[0,1,2,3,4].map(i => <i key={i} style={{ left: i * 25 + '%' }} />)}
        {rating >= 1 && rating <= 5 && <motion.span className="weather-indicator"
          initial={false} animate={{ left: (rating - 1) * 25 + '%' }} transition={{ duration: reduced ? 0 : timing.button, ease }} />}
      </div><span className="weather-endpoint">Hot <Fire size={17} /></span>
    </div><span className="weather-label">{label}</span>
  </div>;
}
export function ScentImage({ src, name, eager = false }: { src: string | null; name: string; eager?: boolean }) {
  return <ImageContent key={src ?? 'empty'} src={src} name={name} eager={eager} />;
}
function ImageContent({ src, name, eager }: { src: string | null; name: string; eager: boolean }) {
  const [failed,setFailed] = useState(false);
  return <div className="scent-image">{src && !failed
    ? <img src={src} alt={name + ' perfume bottle'} loading={eager ? 'eager' : 'lazy'} onError={() => setFailed(true)} />
    : <span className="scent-image-empty"><ImageSquare size={30} aria-hidden /> Image unavailable</span>}</div>;
}
export function ScentCard({ scent, preview = false }: { scent: Scent; preview?: boolean }) {
  return <article className="scent-card">
    <ScentImage src={scent.imageUrl} name={scent.name} />
    <div className="scent-card-body">
      <div><h3>{scent.name}</h3><p className="scent-price">{scent.volumeMl} mL · {publicPrice(scent.sellingPrice)}</p></div>
      <div className="scent-facts"><div><span>Main Notes</span><p>{scent.mainNotes.join(' · ')}</p></div>
        <div><span>Best For</span><p>{scent.bestFor.map(occasionLabel).join(' · ')}</p></div>
        <div><span>Weather</span><WeatherMeter rating={scent.weatherRating} /></div></div>
      <div className="scent-card-end"><span>{scent.availability === 'available' ? 'Available' : 'Out of stock'}</span>
        {!preview && <Link to={'/scents/' + scent.slug}>View scent <ArrowRight size={17} aria-hidden /></Link>}</div>
    </div>
  </article>;
}
export function Inquiry({ scent }: { scent: Pick<Scent, 'name' | 'inquiryUrl'> }) {
  const url = safeInquiry(scent.inquiryUrl);
  if (!url) return null;
  return <div className="scent-inquiry"><a className="public-primary" href={url} target="_blank" rel="noopener noreferrer">
    Inquire on Messenger <ArrowRight size={18} aria-hidden /></a>
    <label>Product name for your message <input value={scent.name} readOnly onFocus={e => e.currentTarget.select()} /></label>
  </div>;
}
export function ScentPresentation({ scent, preview = false }: { scent: Scent; preview?: boolean }) {
  return <div className="scent-detail-grid">
    <ScentImage src={scent.imageUrl} name={scent.name} eager />
    <div className="scent-detail-copy">
      <p className="public-eyebrow">HSI Scent Guide{preview ? ' · Preview' : ''}</p>
      <h1>{scent.name}</h1>
      <p className="scent-price">{scent.volumeMl} mL · {publicPrice(scent.sellingPrice)}</p>
      <p>{scent.availability === 'available' ? 'Available' : 'Out of stock'}</p>
      <p className="scent-intro">{scent.shortDescription}</p>
      <div className="scent-facts">
        <div><span>Scent Profile</span><p>{scent.scentProfile}</p></div>
        <div><span>Main Notes</span><p>{scent.mainNotes.join(' · ')}</p></div>
        <div><span>Best For</span><p>{scent.bestFor.map(occasionLabel).join(' · ')}</p></div>
        <div><span>Weather</span><WeatherMeter rating={scent.weatherRating} /></div>
      </div>
      {!preview && <Inquiry scent={scent} />}
    </div>
  </div>;
}
