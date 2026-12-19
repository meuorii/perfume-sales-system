import { useState } from 'react';
import { manilaToday } from '../business/api';
import { presetPeriod, validPeriod, type Preset, type Period } from './period';
export function usePeriod() {
  const today=manilaToday();
  const [preset,setPreset]=useState<Preset>('month');
  const [custom,setCustom]=useState<Period>(()=>presetPeriod('month',today));
  const period=preset==='custom'?custom:presetPeriod(preset,today);
  return {preset,setPreset,period,custom,setCustom,valid:validPeriod(period)};
}
export type PeriodControlState = ReturnType<typeof usePeriod>;
