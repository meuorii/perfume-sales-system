import { createContext } from 'react';

// Floating controls inside a modal need to sit above its popup portal.
export const ModalContext = createContext(false);

export const DialogPresenceContext = createContext<{
  present: boolean;
  complete: () => void;
} | null>(null);
