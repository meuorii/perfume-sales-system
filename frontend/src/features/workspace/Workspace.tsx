import { useLocation } from 'react-router';
import { AppShell, PageHeading } from '../../components/layout/AppShell';
import { EmptyState } from '../../components/ui/content';

const titles: Record<string, string> = {
  dashboard: 'Dashboard', inventory: 'Products & Inventory', sales: 'Sales',
  expenses: 'Expenses', reports: 'Reports', settings: 'Settings',
};
export function Workspace({ onSignOut, signingOut, error }: {
  onSignOut: () => void; signingOut: boolean; error?: string;
}) {
  const { pathname } = useLocation();
  const id = pathname.split('/')[1] || 'dashboard';
  const title = titles[id] ?? 'Workspace';
  return <AppShell title={title} onSignOut={onSignOut} signingOut={signingOut}>
    <PageHeading title={title} description={id === 'dashboard' ? 'Your private HSI workspace.' : undefined} />
    {error && <p className="auth-notice" role="alert">{error}</p>}
    <div className="preview-return"><EmptyState title={id === 'dashboard' ? 'Workspace ready' : 'Coming in a later phase'}
      description={id === 'dashboard' ? 'Your owner session is active.' : 'This section will be available when its functionality is connected.'} /></div>
  </AppShell>;
}
