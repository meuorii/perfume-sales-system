// Sidebar interaction adapted from Xevrion's Collapsible Sidebar (MIT).
// https://lab.xevrion.dev/lab/collapsible-sidebar
import { useEffect, useId, useState, type ReactNode } from 'react';
import { Link, useLocation } from 'react-router';
import { Dialog } from '@base-ui/react/dialog';
import { LayoutGroup, motion, useReducedMotion } from 'motion/react';
import { SquaresFour, Package, ShoppingBag, Receipt, ChartBar, Gear, BookOpen, SidebarSimple, List, SignOut, X } from '@phosphor-icons/react';
import { BrandLogo } from './BrandLogo';
import { ThemeControl } from '../../app/theme';
import { HeadingReveal, indicatorSpring, structuralSpring } from '../motion/patterns';
import { usePageMotion, usePagePart } from '../motion/pageMotion';
import { Button, Tip } from '../ui/controls';

const navigation = [
  { id: 'dashboard', label: 'Dashboard', icon: SquaresFour },
  { id: 'inventory', label: 'Products & Inventory', icon: Package },
  { id: 'scent-guides', label: 'Scent Guides', icon: BookOpen },
  { id: 'sales', label: 'Sales', icon: ShoppingBag },
  { id: 'expenses', label: 'Expenses', icon: Receipt },
  { id: 'reports', label: 'Reports', icon: ChartBar },
  { id: 'settings', label: 'Settings', icon: Gear },
];
function readCollapsed() {
  try { return localStorage.getItem('hsi-sidebar') === 'collapsed'; } catch { return false; }
}
function SidebarLinks({ collapsed, onNavigate }: { collapsed: boolean; onNavigate?: () => void }) {
  const location = useLocation();
  const reduced = useReducedMotion();
  const groupId = useId();
  const preview = location.pathname.startsWith('/__preview');
  const active = (preview ? location.pathname.split('/')[3] : location.pathname.split('/')[1]) || 'dashboard';
  return <LayoutGroup id={groupId}><nav className={'sidebar-links' + (collapsed ? ' collapsed' : '')} aria-label="Main navigation">
    {navigation.map(({ id, label, icon: Icon }) => {
      const link = <Link to={(preview ? '/__preview/shell/' : '/') + id} className={'nav-link' + (active === id ? ' active' : '')}
        aria-label={label} aria-current={active === id ? 'page' : undefined} onClick={onNavigate}>
        {active === id && <motion.span key={collapsed ? 'compact' : 'expanded'} className="nav-indicator" layout="position" layoutId={collapsed ? 'active-nav-compact' : 'active-nav-expanded'} aria-hidden
          transition={reduced ? { duration: 0 } : indicatorSpring} />}
        <Icon size={20} aria-hidden /><span className="nav-label">{label}</span>
      </Link>;
      return <div key={id}>{collapsed ? <Tip label={label}>{link}</Tip> : link}</div>;
    })}
  </nav></LayoutGroup>;
}
function Sidebar({ collapsed, onToggle, onSignOut, signingOut }: { collapsed: boolean; onToggle: () => void; onSignOut?: () => void; signingOut?: boolean }) {
  const reduced = useReducedMotion();
  return <motion.aside className={'sidebar' + (collapsed ? ' collapsed' : '')} initial={false}
    animate={{ width: collapsed ? 64 : 240 }} transition={reduced ? { duration: 0 } : structuralSpring}>
    <div className="sidebar-brand"><BrandLogo /></div>
    <SidebarLinks collapsed={collapsed} />
    <div className="sidebar-bottom">
      {onSignOut ? <Tip label="Sign out"><button className="nav-link" onClick={onSignOut} disabled={signingOut} aria-label="Sign out">
        <SignOut size={20} aria-hidden /><span className="nav-label">Sign out</span>
      </button></Tip> : <Tip label="Return to sign in"><Link className="nav-link" to="/login" aria-label="Return to sign in">
        <SignOut size={20} aria-hidden /><span className="nav-label">Return to sign in</span>
      </Link></Tip>}
      <button className="sidebar-toggle" onClick={onToggle} aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'} aria-expanded={!collapsed}>
        <SidebarSimple size={21} aria-hidden /><span className="nav-label">Collapse sidebar</span>
      </button>
    </div>
  </motion.aside>;
}
export function AppShell({ title, children, onSignOut, signingOut }: { title: string; children: ReactNode; onSignOut?: () => void; signingOut?: boolean }) {
  const [collapsed, setCollapsed] = useState(readCollapsed);
  const [drawer, setDrawer] = useState(false);
  const [tablet, setTablet] = useState(() => matchMedia('(min-width: 769px) and (max-width: 1023px)').matches);
  useEffect(() => {
    const media = matchMedia('(min-width: 769px) and (max-width: 1023px)');
    const change = () => setTablet(media.matches);
    media.addEventListener('change', change);
    return () => media.removeEventListener('change', change);
  }, []);
  function toggle() {
    const next = !collapsed; setCollapsed(next);
    try { localStorage.setItem('hsi-sidebar', next ? 'collapsed' : 'expanded'); } catch { /* Optional preference. */ }
  }
  return <Dialog.Root open={drawer} onOpenChange={setDrawer}>
    <div className="app-shell">
      <Sidebar collapsed={tablet || collapsed} onToggle={toggle} onSignOut={onSignOut} signingOut={signingOut} />
      <div className="shell-main">
        <header className="page-header">
          <Dialog.Trigger render={<Button variant="ghost" size="icon" className="mobile-menu" aria-label="Open navigation" />}><List size={22} /></Dialog.Trigger>
          <span className="header-context">{title}</span><ThemeControl />
        </header>
        <main className="page-container">{children}</main>
      </div>
    </div>
    <Dialog.Portal><Dialog.Backdrop className="modal-backdrop" /><Dialog.Popup className="drawer-popup">
      <div className="drawer-heading"><BrandLogo /><Dialog.Title className="sr-only">Workspace navigation</Dialog.Title>
        <Dialog.Close render={<Button size="icon" variant="ghost" aria-label="Close navigation" />}><X size={20} /></Dialog.Close>
      </div>
      <Dialog.Description className="sr-only">Workspace navigation</Dialog.Description>
      <SidebarLinks collapsed={false} onNavigate={() => setDrawer(false)} />
      {onSignOut ? <button className="nav-link" disabled={signingOut} onClick={() => { setDrawer(false); onSignOut(); }}><SignOut size={20} />Sign out</button>
        : <Link className="nav-link" to="/login" onClick={() => setDrawer(false)}><SignOut size={20} />Return to sign in</Link>}
    </Dialog.Popup></Dialog.Portal>
  </Dialog.Root>;
}
export function PageHeading({ title, description }: { title: string; description?: string }) {
  const page = usePageMotion();
  const part = usePagePart('heading');
  if (page) return <div className="page-heading" {...part}>{page.ready ? <><h1>{title}</h1>{description && <p className="muted">{description}</p>}</> :
    <div className="heading-skeleton" aria-hidden><div className="skeleton" />{description && <div className="skeleton" />}</div>}</div>;
  return <div className="page-heading"><HeadingReveal><h1>{title}</h1></HeadingReveal>{description && <p className="muted">{description}</p>}</div>;
}
export function PageSection({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
  return <section className="page-section"><div className="section-heading"><h2>{title}</h2>{description && <p className="muted">{description}</p>}</div>{children}</section>;
}

