# HSI project instructions

## Identity
HSI is a private single-owner business workspace. Use the hsi. wordmark where appropriate and the original HSI logo when supplied. Preserve the Precision + Layered Premium direction and Global Components V2.1. Never redraw or recolor the original logo.

## Stack and boundaries
- Frontend uses React, Vite, TypeScript, Tailwind CSS, Base UI, Geist, Phosphor Icons, Motion for React, React Router, Recharts, Sonner and TanStack Table.
- Use React Hook Form and Zod when useful for real forms. Introduce TanStack Query when integrating the real API.
- The planned backend uses Rust, Axum, Tokio, SQLx and Supabase PostgreSQL. The Rust REST API owns authentication and business rules. Use secure single-owner server-side sessions, Argon2id and exact decimal monetary arithmetic.
- Supabase is the managed PostgreSQL database. Do not introduce Supabase Auth, Storage, Realtime or Edge Functions without explicit approval.
- Implement only the approved phase. Inspect existing source first and preserve completed phases. Keep development fixtures isolated. Never create fake production records or authentication.
- Do not add multi-user management, public registration, e-commerce, AI, payment gateways or logo/product uploads.

## Design and motion
- Preserve Graphite + HSI Blue, Dark/Light/System preferences, five surface levels, Geist typography and Phosphor Regular/Duotone.
- Follow the V2.1 sizing and component IDs in docs/DESIGN_SYSTEM.md. Preserve Hirael Login 03 and Xevrion Collapsible Sidebar behavior and attribution when extending them.
- Motion patterns are H01 Magnetic Lift, H02 Cursor Spotlight, H04 Action Reveal, H06 Icon Translation, E01 Masked Text Reveal, E02 Blur-to-Focus, E03 Staggered Spring, E06 Viewport Reveal, A01 Shared Layout Indicator, A02 Rolling Number Ticker, A03 Fluid Content Expansion, A04 Morphing Action Button, A05 Skeleton-to-Content, A06 Theme Morph, P01 Quantity & Total Transition, P02 Progress Fill, P03 Receipt Reveal, P04 Success Checkmark Draw, P05 Stock Number Transition and P06 Chart Path Drawing.
- Centralize timing in the motion tokens and CSS variables. Give each animated property one owner. Use CSS for simple interactions, Motion for layout and complex motion, Recharts for charts and Sonner for toasts. Respect reduced motion and keep content visible and controls usable.
- Do not redesign completed components during feature implementation. Track business integrations separately from reusable presentation.

## Working practices
- Preserve skills-lock.json and original references. Keep secrets, dependencies and build output out of Git.
- Keep installed skills reproducible from their pinned sources. Preserve custom skill sources and shared editor settings. Review tracked ignored files before proposing targeted index cleanup, and never untrack them automatically.
- Run frontend typecheck, lint and build when changing the frontend. Update docs/IMPLEMENTATION.md with truthful verification results and deferred work.

