import { PrecisionSelect } from '../../components/ui/controls';
import { DateRange } from '../../components/ui/segmented';
import type { Preset } from './period';
import type { PeriodControlState } from './usePeriod';
export function PeriodControl({state}:{state:PeriodControlState}) {
  return <div className="period-control"><PrecisionSelect label="Date range" value={state.preset}
    onChange={v=>state.setPreset(v as Preset)} options={[
      {value:'today',label:'Today'},{value:'week',label:'This week'},{value:'month',label:'This month'},
      {value:'year',label:'This year'},{value:'custom',label:'Custom range'},
    ]} />
    {state.preset==='custom' && <DateRange start={state.custom.from} end={state.custom.to}
      onStart={from=>state.setCustom(v=>({...v,from}))} onEnd={to=>state.setCustom(v=>({...v,to}))} />}
    {!state.valid && <p role="alert" className="field-error">Choose a valid range of up to ten years.</p>}
  </div>;
}
