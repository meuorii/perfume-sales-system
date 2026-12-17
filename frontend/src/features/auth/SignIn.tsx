import { useState, type FormEvent } from 'react';
import { ArrowRight, EnvelopeSimple, LockKey } from '@phosphor-icons/react';
import { Button, Field, PasswordField } from '../../components/ui/controls';
import { HeadingReveal } from '../../components/motion/patterns';
import { ThemeControl } from '../../app/theme';

// Floating path geometry adapted from Hirael Login 03.
// MIT · Mohammad Shehadeh · https://hirael.com/blocks/auth/login-03
function FloatingPaths() {
  return <div className="auth-paths" aria-hidden>
    {[1, -1].map(position => <svg key={position} viewBox="0 0 696 600" preserveAspectRatio="xMidYMid slice" fill="none">
      {Array.from({ length: 24 }, (_, i) => {
        const d = `M-${380 - i * 5 * position} -${189 + i * 6} C-${380 - i * 5 * position} -${189 + i * 6} -${312 - i * 5 * position} ${216 - i * 6} ${152 - i * 5 * position} ${343 - i * 6} C${616 - i * 5 * position} ${470 - i * 6} ${684 - i * 5 * position} ${875 - i * 6} ${684 - i * 5 * position} ${875 - i * 6}`;
        return <path key={i} d={d} pathLength={1} stroke="currentColor" strokeWidth={.6 + i * .035}
          strokeOpacity={.16 + i * .028} className="floating-path"
          style={{ animationDuration: (20 + ((i * 7) % 11)) + 's', animationDelay: (-i * .7) + 's' }} />;
      })}
    </svg>)}
  </div>;
}
export function Wordmark() {
  return <span className="wordmark" aria-label="HSI">hsi<span>.</span></span>;
}
export function SignIn() {
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [visible, setVisible] = useState(false);
  const [submitted, setSubmitted] = useState(false);
  const [notice, setNotice] = useState(false);
  const emailError = submitted && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim()) ? 'Enter a valid email address.' : undefined;
  const passwordError = submitted && !password ? 'Enter your password.' : undefined;
  function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault(); setSubmitted(true);
    setNotice(/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim()) && Boolean(password));
  }
  return <main className="auth-layout">
    <aside className="auth-visual">
      <FloatingPaths />
      <div className="auth-brand"><Wordmark /></div>
      <div className="auth-story">
        <div className="story-rule" />
        <HeadingReveal><h1>Your business.<br />In focus.</h1></HeadingReveal>
        <p>Sales. Inventory. Insights.</p>
      </div>
    </aside>
    <section className="auth-main" aria-label="Sign in">
      <div className="auth-tools"><ThemeControl /></div>
      <div className="auth-form-wrap">
        <div className="mobile-brand"><Wordmark /></div>
        <div className="auth-heading"><HeadingReveal blur><h1>Welcome back.</h1></HeadingReveal>
          <p>Sign in to your workspace.</p>
        </div>
        <form className="auth-form" onSubmit={submit} noValidate>
          <Field label="Email address" type="email" autoComplete="username" placeholder="you@example.com" prefix={<EnvelopeSimple size={20} aria-hidden />}
            value={email} onChange={e => { setEmail(e.target.value); setNotice(false); }} error={emailError} required />
          <PasswordField label="Password" autoComplete="current-password" placeholder="Enter your password" prefix={<LockKey size={20} aria-hidden />}
            value={password} onChange={e => { setPassword(e.target.value); setNotice(false); }} error={passwordError}
            visible={visible} onToggle={() => setVisible(v => !v)} required />
          <Button type="submit" size="large" state="idle" className="sign-in-button">Sign in <ArrowRight className="directional" size={19} aria-hidden /></Button>
          {notice && <p className="auth-notice" role="status">Sign-in will be available when authentication is connected in Phase 2.</p>}
        </form>
      </div>
      <div className="auth-foot">HSI <span aria-hidden>·</span> Private workspace</div>
    </section>
  </main>;
}

