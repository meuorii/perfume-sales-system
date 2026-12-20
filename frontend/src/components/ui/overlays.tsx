import { useContext, type ReactNode } from 'react';
import { Dialog } from '@base-ui/react/dialog';
import { X, Info, CheckCircle, Warning, WarningCircle, CircleNotch } from '@phosphor-icons/react';
import { Toaster, toast } from 'sonner';
import { DialogPresenceContext, ModalContext } from './modalContext';

export function PrecisionDialog({ trigger, title, description, icon, children, actions, open, onOpenChange, destructive = false }: {
  trigger?: ReactNode; title: string; description: string; icon?: ReactNode; children?: ReactNode;
  actions?: ReactNode; open?: boolean; onOpenChange?: (open: boolean) => void; destructive?: boolean;
}) {
  const presence = useContext(DialogPresenceContext);
  return <Dialog.Root open={presence && !presence.present ? false : open} onOpenChange={onOpenChange}
    onOpenChangeComplete={next => { if (!next) presence?.complete(); }} modal>
    {trigger && <Dialog.Trigger render={trigger as React.ReactElement} />}
    {/* AppShell has a Dialog.Root for navigation, even when the drawer is closed. */}
    <Dialog.Portal><Dialog.Backdrop forceRender className="modal-backdrop" /><Dialog.Popup className="dialog-popup"><ModalContext.Provider value>
      <div className="dialog-heading">{icon && <span className={'context-icon' + (destructive ? ' destructive-icon' : '')}>{icon}</span>}
        <Dialog.Close className="dialog-close" aria-label="Close dialog"><X size={20} /></Dialog.Close>
        <Dialog.Title className="dialog-title">{title}</Dialog.Title>
        <Dialog.Description className="muted">{description}</Dialog.Description>
      </div>
      {children && <div className="dialog-content">{children}</div>}
      {actions && <div className="dialog-actions">{actions}</div>}
    </ModalContext.Provider></Dialog.Popup></Dialog.Portal>
  </Dialog.Root>;
}

export type ToastKind = 'success' | 'error' | 'warning' | 'info' | 'loading';
const toastIcons = { success: CheckCircle, error: WarningCircle, warning: Warning, info: Info, loading: CircleNotch };
export function notify(kind: ToastKind, title: string, description?: string, action?: { label: string; onClick: () => void }) {
  const Icon = toastIcons[kind];
  return toast(title, { description, action, duration: kind === 'loading' ? Infinity : 4000,
    icon: <Icon size={21} weight="duotone" className={'toast-icon toast-' + kind + (kind === 'loading' ? ' spin' : '')} /> });
}
export function ToastHost({ theme }: { theme: 'dark' | 'light' }) {
  return <Toaster theme={theme} position="bottom-right" closeButton className="hsi-toaster"
    toastOptions={{ className: 'hsi-toast' }} />;
}

