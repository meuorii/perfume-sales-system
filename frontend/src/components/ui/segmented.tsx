import { useId } from 'react';
import { LayoutGroup, motion, useReducedMotion } from 'motion/react';
import { indicatorSpring } from '../motion/patterns';

export function Segmented({ value, options, onChange, label }: {
  value: string; options: { value: string; label: string }[]; onChange: (value: string) => void; label: string;
}) {
  const id = useId();
  const reduced = useReducedMotion();
  return <LayoutGroup id={id}><div className="segmented" role="group" aria-label={label}>
    {options.map(option => <button type="button" key={option.value} aria-pressed={value === option.value} onClick={() => onChange(option.value)}>
      {value === option.value && <motion.span className="segment-indicator" layoutId="selected" aria-hidden transition={reduced ? { duration: 0 } : indicatorSpring} />}
      <span>{option.label}</span>
    </button>)}
  </div></LayoutGroup>;
}
export function DateRange({ start, end, onStart, onEnd }: { start: string; end: string; onStart: (v: string) => void; onEnd: (v: string) => void }) {
  const id = useId();
  return <div className="date-range"><div className="field"><label htmlFor={id + '-start'}>Start date</label><input className="select-trigger" id={id + '-start'} type="date" value={start} max={end || undefined} onChange={e => onStart(e.target.value)} /></div>
    <div className="field"><label htmlFor={id + '-end'}>End date</label><input className="select-trigger" id={id + '-end'} type="date" value={end} min={start || undefined} onChange={e => onEnd(e.target.value)} /></div></div>;
}

