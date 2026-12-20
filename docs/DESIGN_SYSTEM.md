# HSI design system

## Identity
HSI V1 uses the hsi. text wordmark, with an HSI blue period. The original logo was unavailable during Phase 1. Use the original asset unchanged when supplied. The approved direction is Precision + Layered Premium, Global Components V2.1.

## Color
Semantic CSS properties live in `frontend/src/styles/theme.css` and map to Tailwind utilities through `@theme inline`. Components consume these properties. Dark is the default. System follows the operating system and changes live. The initial theme is set in the document before rendering.

| Role | Dark | Light |
| --- | --- | --- |
| Canvas | #090B0D | #F7F9FB |
| Base / sidebar | #0D1116 | #FFFFFF |
| Surface | #11151A | #FFFFFF |
| Elevated | #171C22 | #F1F5F8 |
| Floating | #1B2128 | #FFFFFF |
| Border | #232A33 | #D9E1E7 |
| Optical edge | #35404A | #BAC8D2 |
| Divider | #1B2128 | #E8EDF1 |
| Foreground | #F5F7FA | #111827 |
| Secondary text | #A8B3C2 | #4B5563 |
| Muted text | #7E8A98 | #6B7280 |
| Primary | #67A9C6 | #28627B |
| Primary foreground | #090B0D | #FFFFFF |
| Primary hover | #7DB7D0 | #20536A |
| Accent surface | #1A2B34 | #E4F0F5 |
| Success | #32C48D | #087A51 |
| Warning | #F5B942 | #9A650B |
| Destructive | #F05D5E | #B91C1C |

Additional tokens cover input borders, focus, active states, semantic tints, overlays, skeletons and chart colors. Input borders use a stronger derived tone for control visibility.

## Surfaces and depth
L0 canvas is flat. L1 base supports structural layout. L2 surface holds cards and tables with fine borders. L3 elevated supports selected controls and column headings. L4 floating supports dialogs, menus, tooltips and toasts.

Dark shadows are 0 2px 6px at black .16, 0 8px 24px at black .24, and 0 24px 64px at black .36. Light shadows use 15 23 42 at .04, .08 and .12 respectively. The inset upper edge is white .04 in dark and .70 in light.

## Typography and icons
Geist is packaged locally. Page headings are 32px/600, sections 20px/600, cards 16px/600, body 14px/400, labels 13px/550, supporting text 12px and metrics 24–32px/600. Financial and quantity values use tabular numerals and may wrap. Phosphor Regular is used for controls and navigation, with Duotone for selected contextual icons. Standard icons are 20px, compact icons 16px and contextual icons 24px.

## Dimensions and composition
Buttons are 44px standard, 48px large, 36px compact and 40px icon. Inputs and select triggers are 46px. Controls use 9px radii, menus 12px, cards 16px, dialogs 20px and toasts 14px. Cards use 24px padding. Table rows are at least 64px. Desktop, tablet and mobile page padding is 32px, 24px and 16px. Desktop sidebar widths are 240px and 64px. Tablet uses the compact rail and mobile uses a modal drawer.

The sign-in split follows Hirael Login 03 with the original path geometry adapted to HSI. The sidebar adapts Xevrion's width spring, active indicator, label timing and delayed tooltip. Published source and attribution are retained in `references/components/`.

## Components

| ID | Component | Source under frontend/src | Status |
| --- | --- | --- | --- |
| AUTH01.1 | Precision authentication | `frontend/src/features/auth/SignIn.tsx` | Implemented |
| C01.1 | Precision sidebar | `frontend/src/components/layout/AppShell.tsx` | Implemented |
| C02.1 | Layered precision button | `frontend/src/components/ui/controls.tsx` | Implemented |
| C03.1 | Recessed precision input | `frontend/src/components/ui/controls.tsx` | Implemented |
| C04.1 | Floating precision select | `frontend/src/components/ui/controls.tsx` | Implemented |
| C05.1 | Signature statistics card | `frontend/src/components/ui/content.tsx` | Implemented |
| C05.2 | Product showcase card | `frontend/src/components/ui/content.tsx` | Implemented |
| C06.1 | Precision utility table | `frontend/src/components/ui/table.tsx` | Implemented |
| C07.1 | Floating layered dialog | `frontend/src/components/ui/overlays.tsx` | Implemented |
| C08.1 | Contextual floating toast | `frontend/src/components/ui/overlays.tsx` | Implemented |
| C09.1 | Signature analytics | `frontend/src/components/ui/charts.tsx` | Implemented |

Use controlled props for values and states. Base UI owns select and dialog semantics and focus. The table accepts supplied columns and data, optional controlled pagination and detail rendering. Cards and charts consume supplied values. No business calculations are performed.

C09.1 accepts named chart series and an optional third bar series for financial reporting. Its entrance animation respects reduced motion and does not replay on background data refresh. C06.1 can hide its search field when a page supplies its own filters.

Supporting controls include status indicators, segmented controls, quantity, date ranges, pagination, progress, skeletons, empty/error states and tooltips. Shell and page composition live in `components/layout/`.

## Motion
Motion primitives live in `components/motion/patterns.tsx`. CSS timings are in `styles/theme.css`. Simple hover and focus belong to CSS, layout and complex transitions to Motion, overlays to Base UI-compatible CSS, charts to Recharts and notifications to Sonner.

| Pattern | Name | Implemented presentation |
| --- | --- | --- |
| H01 | Magnetic Lift | Interactive product card |
| H02 | Cursor Spotlight | Optional statistics card |
| H04 | Action Reveal | Product action icon |
| H06 | Icon Translation | Action icons and navigation |
| E01 | Masked Text Reveal | Sign-in headings |
| E02 | Blur-to-Focus | Sign-in heading |
| E03 | Staggered Spring | Preview card group |
| E06 | Viewport Reveal | Preview table section |
| A01 | Shared Layout Indicator | Sidebar and segmented controls |
| A02 | Rolling Number Ticker | Statistics, stock and preview numbers |
| A03 | Fluid Content Expansion | Table details and preview expansion |
| A04 | Morphing Action Button | Controlled button states and sign-in |
| A05 | Skeleton-to-Content | Statistics card content |
| A06 | Theme Morph | Appearance control |
| P01 | Quantity & Total Transition | Quantity and numeric primitives in preview |
| P02 | Progress Fill | Controlled progress in preview |
| P03 | Receipt Reveal | Document reveal primitive in preview |
| P04 | Success Checkmark Draw | Check drawing primitive in preview |
| P05 | Stock Number Transition | Product stock and preview numeric primitive |
| P06 | Chart Path Drawing | Recharts entrance with preview data |

Timing in milliseconds is 150 icon/input, 180 button/dropdown, 120 press, 250 lift/spotlight/indicator, 280 dialog entrance, 180 dialog exit, 200 toast/theme, 300 sidebar, 450 heading/blur, 400 component entrance, 350 number, 500 document, 600 progress, 650 chart. Stagger is 60ms capped at 480ms. Easing is cubic-bezier(.22, 1, .36, 1). Structural springs use zero bounce.

Give each animated property one owner. Keep entrance transforms outside interactive surfaces, and clip image scaling within the image stage. Reduced motion removes decorative movement and preserves visible final states. Continuous paths and skeletons stop under reduced motion.

### Motion lifecycle

Show skeletons only before usable data exists. Keep cached content visible during refresh, identify previous filter results while updating, and offer retry when a refresh fails. Keep card containers mounted across loading and value updates. Dashboard metric groups own their first entrance; other card content uses a single opacity transition. Hover lift is 2px on fine pointers, with optional per-card spotlight. Images retain their contained square stage.

Charts draw once when data first becomes available and retain their state during refresh. Reduced motion shows final content and values immediately and disables drawing, lift and spotlight. The timing tokens above remain authoritative, including the capped 60ms stagger.

### Global coordinated reveal

Each workspace route owns a readiness latch inside the persistent shell. Initial header and toolbar placeholders share the loading state with cards and tables. Essential data releases the latch immediately on success or error. Secondary queries and locally available settings resolve independently. Cached content remains visible during refresh, and previous filter results are identified.

The heading starts at 0ms, toolbar at 60ms, cards at 120ms with 60ms increments, charts at 360ms, secondary panels at 420ms and recent activity at 480ms. Content uses 400ms and headings 450ms with overlapping entrances. Product lists cap their delay at 480ms. CSS translation owns entrance movement while fine-pointer hover uses a separate transform for the 2px lift. Focus immediately reveals controls. Reduced motion disables the entrance and hover movement while preserving state feedback.

## Accessibility and preview
Use visible labels, focus indicators, native controls or Base UI primitives, explicit error messages and meaningful chart summaries. The dialog and drawer use Base UI focus management and dismissal. Tables scroll within their container. Test keyboard navigation, narrow widths, reduced motion and both themes when extending components.

Run `npm run dev` from `frontend` and open `/__preview` to review the real components with isolated fixtures. The preview is excluded from production builds. Local preferences persist across themes without remounting the shell.

Phase 3 extends C05.1 with a numeric formatter for count and currency metrics, C05.2 with average unit cost and margin, and C06.1 with server-managed filtering and pagination. Completed sales use the success status treatment. The product and sales workspaces reuse the existing dialogs, fields, selects and document reveal.

### M04 Modern Editorial product card
The C05.2 editorial variant uses a square, contained product image followed by the brand and volume, product name, price and availability. A subtle divider separates the two-column cost and margin details from the main content. The existing manage action remains in the footer. Long names and amounts wrap, and financial fields can stack in narrow cards.

