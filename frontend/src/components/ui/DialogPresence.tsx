import { useState, type ReactNode } from 'react';
import { DialogPresenceContext } from './modalContext';

// Retain conditionally rendered dialogs until Base UI finishes their exit.
export function DialogPresence({ children }: { children: ReactNode }) {
  const present = children !== false && children != null;
  const [retained, setRetained] = useState<ReactNode>(children);
  if (present && retained !== children) setRetained(children);
  if (!present && retained == null) return null;
  return <DialogPresenceContext.Provider value={{ present, complete: () => { if (!present) setRetained(null); } }}>
    {present ? children : retained}
  </DialogPresenceContext.Provider>;
}
