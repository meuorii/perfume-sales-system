import { useLocation } from 'react-router';
import { AppShell } from '../../components/layout/AppShell';
import { PageMotion } from '../../components/motion/coordination';
import { EmptyState } from '../../components/ui/content';
import { Products } from '../products/Products';
import { Sales } from '../sales/Sales';
import { Dashboard } from '../insights/Dashboard';
import { Expenses } from '../insights/Expenses';
import { Reports } from '../insights/Reports';
import { Settings } from '../insights/Settings';
import { GuideManager } from '../scents/GuideManager';

const titles: Record<string, string> = {
  dashboard: 'Dashboard', inventory: 'Products & Inventory', sales: 'Sales',
  expenses: 'Expenses', reports: 'Reports', settings: 'Settings',
  'scent-guides': 'Scent Guides',
};
export function Workspace({ onSignOut, signingOut, error }: {
  onSignOut: () => void; signingOut: boolean; error?: string;
}) {
  const { pathname } = useLocation();
  const id = pathname.split('/')[1] || 'dashboard';
  const title = titles[id] ?? 'Workspace';
  return <AppShell title={title} onSignOut={onSignOut} signingOut={signingOut}>
    {error && <p className="auth-notice" role="alert">{error}</p>}
    <PageMotion key={id}>
    {id === 'inventory' ? <Products /> : id === 'sales' ? <Sales /> : id === 'dashboard' ? <Dashboard /> :
      id === 'expenses' ? <Expenses /> : id === 'reports' ? <Reports /> : id === 'settings' ? <Settings /> : id === 'scent-guides' ? <GuideManager /> : <EmptyState title="Workspace unavailable" description="Choose a workspace from the navigation." />}
    </PageMotion>
  </AppShell>;
}
