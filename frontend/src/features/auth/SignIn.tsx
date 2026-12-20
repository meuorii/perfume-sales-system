import { useState } from 'react';
import { useNavigate } from 'react-router';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { useSignIn } from './queries';
import { errorMessage } from './api';
import { ArrowRight, EnvelopeSimple, LockKey } from '@phosphor-icons/react';
import { Button, Field, PasswordField } from '../../components/ui/controls';
import { HeadingReveal } from '../../components/motion/patterns';
import { ThemeControl } from '../../app/theme';
import { BrandLogo } from '../../components/layout/BrandLogo';

// Floating path geometry adapted from Hirael Login 03.
// MIT · Mohammad Shehadeh · https://hirael.com/blocks/auth/login-03
function FloatingPaths() {
  return <div className="auth-paths" aria-hidden>
    {[1, -1].map(position => <svg key={position} viewBox="0 0 696 600" preserveAspectRatio="xMidYMid slice" fill="none">
      {Array.from({ length: 24 }, (_, i) => {
        const d = `M-${380 - i * 5 * position} -${189 + i * 6} C-${380 - i * 5 * position} -${189 + i * 6} -${312 - i * 5 * position} ${216 - i * 6} ${152 - i * 5 * position} ${343 - i * 6} C${616 - i * 5 * position} ${470 - i * 6} ${684 - i * 5 * position} ${875 - i * 6} ${684 - i * 5 * position} ${875 - i * 6}`;
        return <path key={i} d={d} pathLength={1} stroke="currentColor" strokeWidth={.6 + i * .035}
          strokeOpacity={.16 + i * .028} className="floating-path"
          style={{ animationDuration: (2 + ((i * 7) % 11) / 10) + 's', animationDelay: (-i * .03) + 's' }} />;
      })}
    </svg>)}
  </div>;
}
const loginSchema = z.object({
  email: z.string().trim().email('Enter a valid email address.').max(254),
  password: z.string().min(1, 'Enter your password.').max(1024),
});
export function SignIn() {
  const navigate = useNavigate();
  const login = useSignIn();
  const { register, handleSubmit, formState: { errors } } = useForm<z.infer<typeof loginSchema>>({
    resolver: zodResolver(loginSchema), defaultValues: { email: '', password: '' },
  });
  const [visible, setVisible] = useState(false);
  const submit = handleSubmit(data => {
    login.mutate(data, { onSuccess: () => { login.reset(); navigate('/dashboard', { replace: true }); } });
  });
  return <main className="auth-layout">
    <aside className="auth-visual">
      <FloatingPaths />
      <div className="auth-brand auth-logo-enter"><BrandLogo /></div>
      <div className="auth-story">
        <div className="story-rule" />
        <HeadingReveal><h1>Your business.<br />In focus.</h1></HeadingReveal>
        <p>Sales. Inventory. Insights.</p>
      </div>
    </aside>
    <section className="auth-main" aria-label="Sign in">
      <div className="auth-tools"><ThemeControl /></div>
      <div className="auth-form-wrap auth-sequence">
        <div className="mobile-brand auth-logo-enter"><BrandLogo /></div>
        <div className="auth-heading"><h1>Welcome back.</h1>
          <p>Sign in to your workspace.</p>
        </div>
        <form className="auth-form" onSubmit={submit} noValidate>
          <Field className="auth-email" label="Email address" type="email" autoComplete="username" placeholder="you@example.com" prefix={<EnvelopeSimple size={20} aria-hidden />}
            {...register('email')} error={errors.email?.message} disabled={login.isPending} required />
          <PasswordField className="auth-password" label="Password" autoComplete="current-password" placeholder="Enter your password" prefix={<LockKey size={20} aria-hidden />}
            {...register('password')} error={errors.password?.message} disabled={login.isPending}
            visible={visible} onToggle={() => setVisible(v => !v)} required />
          <Button type="submit" size="large" state={login.isPending ? 'loading' : 'idle'} className="sign-in-button">Sign in <ArrowRight className="directional" size={19} aria-hidden /></Button>
          {login.isError && <p className="auth-notice" role="alert">{errorMessage(login.error)}</p>}
        </form>
      </div>
      <div className="auth-foot">HSI <span aria-hidden>·</span> Private workspace</div>
    </section>
  </main>;
}

