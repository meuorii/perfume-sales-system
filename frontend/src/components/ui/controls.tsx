import { useContext, useId, type ButtonHTMLAttributes, type InputHTMLAttributes, type ReactElement, type ReactNode, type TextareaHTMLAttributes } from 'react';
import { Select } from '@base-ui/react/select';
import { Tooltip } from '@base-ui/react/tooltip';
import { ModalContext } from './modalContext';
import { CaretDown, Check, CircleNotch, Eye, EyeSlash, Minus, Plus, WarningCircle } from '@phosphor-icons/react';

export type ButtonVariant = 'primary' | 'secondary' | 'outline' | 'ghost' | 'destructive';
export type ActionState = 'idle' | 'loading' | 'success' | 'error';
export function Button({ variant = 'primary', size = 'standard', state, className = '', children, disabled, ...props }:
  ButtonHTMLAttributes<HTMLButtonElement> & { variant?: ButtonVariant; size?: 'compact' | 'standard' | 'large' | 'icon'; state?: ActionState }) {
  return <button type="button" {...props} disabled={disabled || state === 'loading'} aria-busy={state === 'loading' || undefined}
    className={`button button-${variant} button-${size} ${className}`}>
    {state ? <span className="action-morph">
      <span data-visible={state === 'idle'} aria-hidden={state !== 'idle'}>{children}</span>
      <span data-visible={state === 'loading'} aria-hidden={state !== 'loading'}><CircleNotch className={state === 'loading' ? 'spin' : ''} size={19} aria-hidden /> Loading</span>
      <span data-visible={state === 'success'} aria-hidden={state !== 'success'}><Check size={19} aria-hidden /> Complete</span>
      <span data-visible={state === 'error'} aria-hidden={state !== 'error'}><WarningCircle size={19} aria-hidden /> Try again</span>
    </span> : children}
  </button>;
}

type FieldProps = Omit<InputHTMLAttributes<HTMLInputElement>, 'prefix' | 'size'> & {
  label: string; help?: string; error?: string; prefix?: ReactNode; suffix?: ReactNode; trailing?: ReactNode;
};
export function Field({ label, help, error, prefix, suffix, trailing, id: suppliedId, className = '', ...props }: FieldProps) {
  const generated = useId();
  const id = suppliedId ?? generated;
  const message = error || help;
  return <div className={'field ' + className}>
    <label htmlFor={id}>{label}</label>
    <div className={'input-wrap' + (error ? ' invalid' : '') + (props.disabled ? ' is-disabled' : '')}>
      {prefix && <span className="input-affix">{prefix}</span>}
      <input {...props} id={id} aria-invalid={error ? true : undefined} aria-describedby={message ? id + '-message' : undefined} />
      {suffix && <span className="input-affix">{suffix}</span>}{trailing}
    </div>
    {message && <p id={id + '-message'} className={error ? 'field-error' : 'help'}>{error ? 'Error: ' : ''}{message}</p>}
  </div>;
}

export function PasswordField({ visible, onToggle, ...props }: FieldProps & { visible: boolean; onToggle: () => void }) {
  const Icon = visible ? EyeSlash : Eye;
  return <Field {...props} type={visible ? 'text' : 'password'}
    trailing={<button type="button" className="field-action" onClick={onToggle} aria-label={visible ? 'Hide password' : 'Show password'}><Icon size={20} aria-hidden /></button>} />;
}

export function TextArea({ label, id: suppliedId, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement> & { label: string }) {
  const generated = useId(); const id = suppliedId ?? generated;
  return <div className="field"><label htmlFor={id}>{label}</label><textarea className="textarea" id={id} {...props} /></div>;
}

export function Quantity({ value, onChange, min = 0, max = 99, label = 'Quantity' }: {
  value: number; onChange: (value: number) => void; min?: number; max?: number; label?: string;
}) {
  const id = useId();
  return <div className="field"><label htmlFor={id}>{label}</label><div className="quantity input-wrap">
    <button type="button" aria-label={'Decrease ' + label} disabled={value <= min} onClick={() => onChange(Math.max(min, value - 1))}><Minus size={18} /></button>
    <input id={id} type="number" min={min} max={max} value={value} onChange={e => {
      if (e.target.value !== '') onChange(Math.min(max, Math.max(min, Number(e.target.value))));
    }} />
    <button type="button" aria-label={'Increase ' + label} disabled={value >= max} onClick={() => onChange(Math.min(max, value + 1))}><Plus size={18} /></button>
  </div></div>;
}

export type SelectOption = { value: string; label: string; disabled?: boolean };
export function PrecisionSelect({ label, value, onChange, options, leading }: {
  label: string; value: string; onChange: (value: string) => void; options: SelectOption[]; leading?: ReactNode;
}) {
  const id = useId();
  const inModal = useContext(ModalContext);
  return <div className="field"><label id={id}>{label}</label>
    <Select.Root value={value} onValueChange={v => { if (v !== null) onChange(v); }} items={options}>
      <Select.Trigger className="select-trigger" aria-labelledby={id}>
        {leading}<Select.Value /><Select.Icon className="select-chevron"><CaretDown size={17} /></Select.Icon>
      </Select.Trigger>
      <Select.Portal><Select.Positioner sideOffset={6} className={'select-positioner' + (inModal ? ' modal-select-positioner' : '')}>
        <Select.Popup className="select-popup"><Select.List>
          {options.map(option => <Select.Item key={option.value} value={option.value} disabled={option.disabled} className="select-item">
            <Select.ItemText>{option.label}</Select.ItemText><Select.ItemIndicator><Check size={17} /></Select.ItemIndicator>
          </Select.Item>)}
        </Select.List></Select.Popup>
      </Select.Positioner></Select.Portal>
    </Select.Root>
  </div>;
}

export function Tip({ label, children }: { label: string; children: ReactElement }) {
  return <Tooltip.Root><Tooltip.Trigger delay={400} render={children} />
    <Tooltip.Portal><Tooltip.Positioner side="right" sideOffset={8} className="tip-positioner">
      <Tooltip.Popup className="tooltip">{label}</Tooltip.Popup>
    </Tooltip.Positioner></Tooltip.Portal>
  </Tooltip.Root>;
}

