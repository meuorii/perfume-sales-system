import { useState } from 'react';
import { Link, useLocation } from 'react-router';
import type { SortingState } from '@tanstack/react-table';
import { ChartLineUp, CurrencyCircleDollar, Package, Info, ArrowRight, WarningCircle } from '@phosphor-icons/react';
import { AppShell, PageHeading, PageSection } from '../components/layout/AppShell';
import { Button, Field, PasswordField, PrecisionSelect, Quantity, TextArea, type ButtonVariant, type ActionState } from '../components/ui/controls';
import { PrecisionDialog, notify, type ToastKind } from '../components/ui/overlays';
import { EmptyState, ProductCard, Skeleton, StatisticsCard, StatusBadge, type Status } from '../components/ui/content';
import { UtilityTable } from '../components/ui/table';
import { AnalyticsChart } from '../components/ui/charts';
import { DateRange, Segmented } from '../components/ui/segmented';
import { AnimatedNumber, CheckDraw, DocumentReveal, Expansion, Progress, StaggerGroup, ViewportReveal } from '../components/motion/patterns';
import { useTheme, type Preference } from '../app/theme';
import { chartData, columns, products, rows, exampleUnitAmount } from './fixtures/examples';

const variants: ButtonVariant[] = ['primary', 'secondary', 'outline', 'ghost', 'destructive'];
const statuses: Status[] = ['Paid', 'Pending', 'Cancelled', 'Voided', 'Available', 'Out of stock', 'Archived'];
const kinds: ToastKind[] = ['success', 'error', 'warning', 'info', 'loading'];
const appearances = [{ value: 'dark', label: 'Dark' }, { value: 'light', label: 'Light' }, { value: 'system', label: 'System' }];
const navTitles: Record<string, string> = { dashboard: 'Dashboard', inventory: 'Products & Inventory', sales: 'Sales', expenses: 'Expenses', reports: 'Reports', settings: 'Settings' };
export default function ComponentPreview() {
  const location = useLocation();
  const shellPage = location.pathname.startsWith('/__preview/shell/') ? location.pathname.split('/')[3] : undefined;
  const title = shellPage ? navTitles[shellPage] || 'Shell preview' : 'Component preview';
  return <AppShell title={title}>
    {shellPage ? <><PageHeading title={title} description="Development shell navigation preview." />
      <div className="preview-return"><EmptyState title="Page foundation" description="Business functionality will be connected in a later phase."
        action={<Link className="button button-outline" to="/__preview">Return to component preview <ArrowRight size={18} /></Link>} /></div></> : <Workspace />}
  </AppShell>;
}
function Workspace() {
  const { preference, setPreference } = useTheme();
  const [text, setText] = useState('');
  const [password, setPassword] = useState('');
  const [visible, setVisible] = useState(false);
  const [selection, setSelection] = useState('cash');
  const [quantity, setQuantity] = useState(3);
  const [search, setSearch] = useState('');
  const [sorting, setSorting] = useState<SortingState>([]);
  const [pagination, setPagination] = useState({ pageIndex: 0, pageSize: 2 });
  const [expanded, setExpanded] = useState(false);
  const [state, setState] = useState<ActionState>('idle');
  const [progress, setProgress] = useState(64);
  const [start, setStart] = useState('');
  const [end, setEnd] = useState('');
  const [dialog, setDialog] = useState(false);
  const [demoDialog, setDemoDialog] = useState(false);
  const [metricState, setMetricState] = useState('zero');
  const [productState, setProductState] = useState('out');
  const [chartState, setChartState] = useState('data');
  const [formDialog, setFormDialog] = useState(false);
  const [dialogText, setDialogText] = useState('');
  const [dialogState, setDialogState] = useState('form');
  const [destructiveDialog, setDestructiveDialog] = useState(false);
  return <>
    <PageHeading title="Global components" description="Development workspace for HSI V2.1 components and interaction states." />
    <PageSection title="Identity & appearance" description="Graphite + HSI Blue · Precision + Layered Premium">
      <div className="preview-panel identity-panel"><div className="identity-wordmark">hsi<span>.</span><p className="help">HSI · V1</p></div>
        <Segmented label="Appearance" value={preference} options={appearances} onChange={v => setPreference(v as Preference)} /></div>
      <div className="swatches">{['background', 'sidebar', 'surface', 'surface-elevated', 'surface-floating', 'primary', 'success', 'warning', 'destructive'].map(token =>
        <div key={token}><span style={{ background: 'var(--' + token + ')' }} /><small>{token}</small></div>)}</div>
      <div className="preview-panel type-sample"><h1>Geist typography</h1><h2>Section heading</h2><h3>Card heading</h3><p>Body text · 0123456789 · ₱1,234.56</p><p className="help">Supporting text</p></div>
    </PageSection>
    <PageSection title="Buttons & fields">
      <div className="preview-panel"><div className="control-row">{variants.map(v => <Button key={v} variant={v} onClick={() => notify('info', 'Preview button', 'Selected variant: ' + v)}>{v}</Button>)}
        <Button size="icon" variant="outline" aria-label="Example information" onClick={() => notify('info', 'Preview information')}><Info size={20} /></Button></div>
        <div className="control-row"><Segmented label="Button state" value={state} options={['idle','loading','success','error'].map(v => ({ value: v, label: v }))} onChange={v => setState(v as ActionState)} />
          <Button state={state} disabled={state === 'idle'}>Action</Button></div></div>
      <div className="preview-panel field-grid">
        <Field label="Text input" value={text} onChange={e => setText(e.target.value)} placeholder="Enter text" help="Local preview value" />
        <PasswordField label="Password input" value={password} onChange={e => setPassword(e.target.value)} visible={visible} onToggle={() => setVisible(!visible)} />
        <Field label="Currency input" inputMode="decimal" prefix="₱" suffix="PHP" placeholder="0.00" />
        <Field label="Invalid input" defaultValue="Example" error="Enter a valid value." />
        <Field label="Search input" type="search" placeholder="Search" />
        <PrecisionSelect label="Select" value={selection} onChange={setSelection} options={[{ value: 'cash', label: 'Cash' }, { value: 'gcash', label: 'GCash' }, { value: 'bank', label: 'Bank transfer' }, { value: 'disabled', label: 'Unavailable', disabled: true }]} />
        <Quantity value={quantity} onChange={setQuantity} min={0} max={10} />
        <TextArea label="Notes" placeholder="Enter notes" />
        <Field label="Read-only field" value="Example value" readOnly />
        <Field label="Disabled field" value="Unavailable" disabled />
        <DateRange start={start} end={end} onStart={setStart} onEnd={setEnd} />
      </div>
    </PageSection>
    <PageSection title="Cards" description="Illustrative values for component review.">
      <div className="preview-grid stats-grid"><StaggerGroup>{[
        <StatisticsCard key="a" label="Example value" value={12500} icon={CurrencyCircleDollar} support="Illustrative metric" spotlight />,
        <StatisticsCard key="b" label="Negative value" value={-2400} icon={ChartLineUp} support="Illustrative metric" />,
        <StatisticsCard key="c" label="Loading" icon={Package} loading />,
      ]}</StaggerGroup></div>
      <div className="preview-panel">
        <Segmented label="Metric state" value={metricState} onChange={setMetricState}
          options={['zero', 'long', 'empty', 'error', 'loading'].map(v => ({ value: v, label: v }))} />
        <StatisticsCard label="Metric state example" icon={ChartLineUp} value={metricState === 'long' ? 123456789.12 : metricState === 'zero' ? 0 : undefined}
          loading={metricState === 'loading'} error={metricState === 'error' ? 'Example metric unavailable.' : undefined} />
      </div>
      <div className="preview-grid">{products.map(p => <ProductCard key={p.name} {...p} onManage={() => notify('info', 'Preview action', 'No product changes were made.')} onContext={() => setDemoDialog(true)} />)}</div>
      <div className="preview-panel">
        <Segmented label="Product state" value={productState} onChange={setProductState}
          options={['out', 'archived', 'loading', 'long name'].map(v => ({ value: v, label: v }))} />
        <ProductCard {...products[0]} variant="editorial" onManage={() => notify('info', 'Preview action', 'No product changes were made.')} name={productState === 'long name' ? 'Example fragrance with a longer product name for layout review' : products[0].name}
          status={productState === 'out' ? 'Out of stock' : 'Available'} stock={productState === 'out' ? 0 : 24}
          archived={productState === 'archived'} loading={productState === 'loading'} />
      </div>
    </PageSection>
    <ViewportReveal><PageSection title="Utility table">
      <UtilityTable title="Example records" description="Search and sort local fixtures." data={rows} columns={columns} search={search}
        onSearch={v => { setSearch(v); setPagination(p => ({ ...p, pageIndex: 0 })); }} sorting={sorting} onSorting={setSorting}
        pagination={pagination} onPagination={setPagination} renderDetails={row => <p className="muted">Example reference {row.reference}</p>} />
    </PageSection></ViewportReveal>
    <PageSection title="Dialogs & notifications">
      <div className="preview-panel control-row">
        <PrecisionDialog trigger={<Button variant="outline">Open dialog</Button>} open={formDialog} onOpenChange={setFormDialog}
          title="Example dialog" description="Review the dialog and its actions." icon={<Info size={24} weight="duotone" />}
          actions={<Button variant="secondary" onClick={() => setFormDialog(false)}>Close</Button>}>
          <Segmented label="Dialog presentation" value={dialogState} onChange={setDialogState}
            options={['form', 'loading', 'error'].map(v => ({ value: v, label: v }))} />
          {dialogState === 'form' ? <Field label="Example field" placeholder="Type here" value={dialogText} onChange={e => setDialogText(e.target.value)} /> :
            dialogState === 'loading' ? <div role="status" aria-label="Loading example"><Skeleton className="sk-line" /><Skeleton className="sk-value" /></div> :
              <EmptyState title="Example error" description="This is a development error state." error />}
        </PrecisionDialog>
        <PrecisionDialog trigger={<Button variant="outline">Confirmation</Button>} open={dialog} onOpenChange={setDialog}
          title="Confirm preview" description="This example changes no business records."
          actions={<><Button variant="outline" onClick={() => setDialog(false)}>Cancel</Button><Button onClick={() => setDialog(false)}>Confirm</Button></>} />
        <PrecisionDialog trigger={<Button variant="outline">Destructive confirmation</Button>} open={destructiveDialog} onOpenChange={setDestructiveDialog}
          title="Example destructive action" description="This preview does not change any records." destructive icon={<WarningCircle size={24} weight="duotone" />}
          actions={<><Button variant="outline" onClick={() => setDestructiveDialog(false)}>Cancel</Button><Button variant="destructive" onClick={() => setDestructiveDialog(false)}>Confirm example</Button></>} />
        {kinds.map(k => <Button key={k} variant="ghost" onClick={() => notify(k, 'Preview: ' + k, 'Development notification only.')}>{k}</Button>)}
      </div>
      <PrecisionDialog open={demoDialog} onOpenChange={setDemoDialog} title="Product details preview" description="Illustrative presentation only."
        actions={<Button variant="secondary" onClick={() => setDemoDialog(false)}>Close</Button>} />
    </PageSection>
    <PageSection title="Analytics" description="Static development data.">
      <Segmented label="Chart state" value={chartState} onChange={setChartState}
        options={['data', 'zero', 'empty', 'loading', 'error'].map(v => ({ value: v, label: v }))} />
      <div className="preview-grid charts-grid">{(['area', 'bar'] as const).map(kind =>
        <AnalyticsChart key={kind} title={kind === 'area' ? 'Area chart' : 'Grouped bar chart'} kind={kind}
          data={chartState === 'empty' ? [] : chartState === 'zero' ? chartData.map(d => ({ ...d, primary: 0, secondary: 0 })) : chartData}
          loading={chartState === 'loading'} error={chartState === 'error' ? 'Example chart unavailable.' : undefined} />)}</div>
    </PageSection>
    <PageSection title="States & motion">
      <div className="preview-panel"><div className="control-row">{statuses.map(s => <StatusBadge key={s} status={s} />)}</div>
        <Progress value={progress} label="Example progress" /><div className="control-row">
          <Button variant="outline" onClick={() => setProgress(p => p >= 100 ? 0 : p + 10)}>Change progress</Button>
          <Button variant="outline" onClick={() => setExpanded(v => !v)} aria-expanded={expanded}>Toggle expansion</Button>
          <span><AnimatedNumber value={quantity} /> units</span>
          <span>Example total <AnimatedNumber value={quantity * exampleUnitAmount} format={n => '₱' + n.toFixed(2)} /></span>
        </div>
        <Expansion open={expanded}><p className="muted">Expanded content remains available while open.</p></Expansion>
        <DocumentReveal><p className="inline-icon"><CheckDraw /> Reusable reveal</p></DocumentReveal>
      </div>
      <div className="preview-grid"><EmptyState title="No items yet" description="Items will appear here when available." />
        <EmptyState title="Unable to load" description="The example could not be displayed." error />
        <div className="preview-panel"><p className="help">Skeleton</p><Skeleton className="sk-line" /><Skeleton className="sk-value" /></div></div>
    </PageSection>
  </>;
}

