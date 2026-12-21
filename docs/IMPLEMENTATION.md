# HSI implementation tracker

## Public Scent Guide V2.1 — Complete Premium Redesign

The homepage preserves the campaign photograph at its intrinsic ratio across screen sizes. Desktop copy sits over the left side of the photograph and mobile copy appears below it. The public header includes an animated active indicator, compact mobile navigation and the existing theme control. The footer includes brand and navigation links.

Featured scents use a lead photograph when three results are available. The collection preview uses a compact grid and avoids repeating featured entries. Occasion links use open navigation rows. Public cards place full photographs above the name, price, volume, description and notes. Catalog controls support individual filter removal and retain results during updates.

Detail pages pair a large photograph with identity and inquiry, followed by ordered notes, profile, occasions and weather. Owner previews retain their separate presentation. Existing API contracts, image access, themes and business data remain unchanged.

Motion uses the project easing and timing tokens for navigation, text entrances, section reveals, card stagger and weather indicators. Reduced motion disables decorative movement.

Typecheck, lint, 32 unit tests and the production build passed. Lint reported eight existing warnings and Vite reported a large bundle. Browser attempts timed out connecting to the local preview, so visual inspection at the requested widths and theme combinations remains outstanding. No backend or database changes were made.

## Public Scent Guide V2 — Luxury Fragrance Editorial

The public homepage, collection and scent detail routes now use a photographic campaign hero, editorial spacing, responsive product cards and occasion navigation. The catalog retains URL-backed filters, search and pagination. Details retain the supplied notes, weather recommendation, related scent order and safe Messenger inquiry.

The supplied `frontend/public/hsi-hero.png` is preserved alongside the optimized `frontend/public/hsi-forest-hero.webp` used by the hero. The hero loads independently of the catalog. Tablet and mobile layouts place copy below an intentional photographic crop. No dedicated portrait asset was supplied. A dark surface and readable copy remain available if the image fails.

Shared cards and product presentations retain a preview mode for the owner workspace. Public styling is scoped to the public shell. Motion uses existing timing and easing tokens for entrances, disclosures, card transitions and weather indicators. Reduced-motion preferences suppress decorative movement. The existing dark, light and system themes remain in use.

Public API contracts and private image proxy behavior are unchanged. No backend or database changes, imports, publication or production writes were required.

Typecheck, lint, all 30 frontend unit tests and the production build passed. Lint reports eight existing warnings, and Vite reports a large bundle. The local preview server started, but the browser could not connect to either localhost address. Responsive layouts, theme appearance and keyboard behavior still need visual verification in a connected browser. Admin preview rendering is covered by the scent tests.

## Repository hygiene

Phase 1.1 refined the root `.gitignore` for frontend output, private configuration, Cargo artifacts, Supabase local metadata, database backups, runtime exports, diagnostics, deployment tools and local editor/agent state. Source, migrations, SQLx metadata, configuration templates, lockfiles, references and shared editor settings remain trackable.

The repository already tracked 229 installed skill files. Their Git blob hashes match the source trees at the commits pinned in `skills-lock.json`. The ignore rules now target those named installations, leaving other custom skills trackable. Existing tracked files were preserved. Review any intentional local additions within an ignored installation before using `git add -f`.

No index cleanup, file deletion, commit or push was performed. Future implementation phases remain unchanged.

## Roadmap
| Phase | Scope | Status |
| --- | --- | --- |
| 1 | Frontend Foundation & Global Design System | Implemented |
| 2 | Backend Foundation & Authentication | Source implemented, setup pending |
| 3 | Inventory, Sales & Receipts | Source implemented; live setup and verification pending |
| 4 | Dashboard, Expenses, Reports & Settings | Source implemented; live verification pending |
| 5 | Integration, Quality & Security Review | Not started |

## Phase 1

The frontend is in `frontend/`. React, Vite and TypeScript form the application foundation. Tailwind 4 maps semantic tokens, Base UI provides accessible overlays and selects, and Geist is bundled locally. Phosphor, Motion, Recharts, Sonner, React Router and TanStack Table complete the approved stack. TanStack Table v8 was selected for its stable API. React Hook Form, Zod and TanStack Query remain deferred until needed.

The default route leads to the sign-in presentation. Form validation runs locally and valid submission reports that authentication awaits Phase 2. No credentials are sent or stored. The development-only `/__preview` route contains isolated fixtures and a route-aware shell. Production builds exclude the preview. The route flag has no security role.

### Components
| ID | Component | Status |
| --- | --- | --- |
| AUTH01.1 | Precision authentication | Implemented |
| C01.1 | Precision sidebar | Implemented |
| C02.1 | Layered precision button | Implemented |
| C03.1 | Recessed precision input | Implemented |
| C04.1 | Floating precision select | Implemented |
| C05.1 | Signature statistics card | Implemented |
| C05.2 | Product showcase card | Implemented |
| C06.1 | Precision utility table | Implemented |
| C07.1 | Floating layered dialog | Implemented |
| C08.1 | Contextual floating toast | Implemented |
| C09.1 | Signature analytics | Implemented |

Implemented means source and behavior are present. Desktop sign-in and the top of the preview were visually inspected in dark mode, and the preview was inspected in light mode. Full keyboard, mobile, tablet, reduced-motion and component-state visual audits remain unverified.

### Motion
| ID | Pattern | Primitive | Presentation | Business integration |
| --- | --- | --- | --- | --- |
| H01 | Magnetic Lift | Implemented | Interactive product card | None |
| H02 | Cursor Spotlight | Implemented | Optional statistics card | None |
| H04 | Action Reveal | Implemented | Product action icon | None |
| H06 | Icon Translation | Implemented | Action icons and navigation | None |
| E01 | Masked Text Reveal | Implemented | Sign-in headings | None |
| E02 | Blur-to-Focus | Implemented | Sign-in heading | None |
| E03 | Staggered Spring | Implemented | Preview card group | None |
| E06 | Viewport Reveal | Implemented | Preview table section | None |
| A01 | Shared Layout Indicator | Implemented | Sidebar and segmented controls | None |
| A02 | Rolling Number Ticker | Implemented | Statistics, stock and preview numbers | None |
| A03 | Fluid Content Expansion | Implemented | Table details and preview expansion | None |
| A04 | Morphing Action Button | Implemented | Controlled button states and sign-in | None |
| A05 | Skeleton-to-Content | Implemented | Statistics card content | None |
| A06 | Theme Morph | Implemented | Appearance control | None |
| P01 | Quantity & Total Transition | Implemented | Quantity and numeric primitives in preview | Phase 3 |
| P02 | Progress Fill | Implemented | Controlled progress in preview | Phase 4 |
| P03 | Receipt Reveal | Implemented | Document reveal primitive in preview | Phase 3 |
| P04 | Success Checkmark Draw | Implemented | Check drawing primitive in preview | Phase 3 |
| P05 | Stock Number Transition | Implemented | Product stock and preview numeric primitive | Phase 3 |
| P06 | Chart Path Drawing | Implemented | Recharts entrance with preview data | Phase 4 |

All rows refer to reusable presentation. Business integrations remain deferred to the phases listed. Preview examples are local and do not trigger business operations.

### References
The workspace initially contained skills-lock.json, .agents and Git metadata. No original logo, product images or local component references were present. Published registry sources were retrieved into `references/components/`.

- Hirael Login 03, MIT, Mohammad Shehadeh. Source from https://hirael.com/r/login-03.json. Split composition and floating path geometry were adapted with HSI colors, typography and fields.
- Xevrion Collapsible Sidebar, MIT. Source from https://lab.xevrion.dev/r/collapsible-sidebar.json. Width and indicator spring timings, delayed labels and tooltips informed the route-aware adaptation.
- Text-only hsi. and neutral image placeholders are used pending original assets.

### Design skills
The installed local `impeccable`, `ui-ux-pro-max`, `no-ai-design-slop` and `emil-design-eng` instructions were read and applied. The Impeccable context launcher could not create its external cache, so local guidance and the approved specification were used directly. No backend skills were used.

### Verification
- TypeScript: `npm run typecheck` passed.
- ESLint: `npm run lint` passed with advisory Fast Refresh and TanStack compiler compatibility warnings.
- Production: `npm run build` passed with a chunk-size warning.
- Brief interactive inspection covered desktop sign-in and the preview in dark and light appearances. No automated browser test suite or frame-rate measurement was run.
- Review narrow widths, keyboard focus and restoration, select and dialog behavior, reduced motion, and remaining preview states manually before release.

### Phase 2 prerequisites
Review the frontend and supply the original logo and product images when available. Phase 2 requires an approved Rust API contract, secure session and CSRF design, owner provisioning, and authorized Supabase PostgreSQL configuration. No credentials are needed for Phase 1.

## Phase 2

### Implemented

- Rust modular Axum/Tokio API with SQLx PostgreSQL pooling, validated environment configuration, verified hosted TLS and sanitized errors and tracing.
- Versioned migration `20261217000100_initial_auth.sql` creates the private hsi schema's owner and session tables. The database enforces a single owner. Administrative migration, interactive provisioning and bounded session cleanup are explicit commands.
- Separate runtime and administrative credentials, with restricted grants in `backend/ops/runtime-role.sql`. Runtime cannot insert owners. Private schema privileges provide isolation; RLS is not enabled.
- Argon2id uses 19 MiB, two iterations and parallelism one. Opaque 256-bit tokens are stored as SHA-256 digests. HttpOnly SameSite=Lax cookies, expiration, revocation, session-bound HMAC CSRF tokens and exact Origin checks protect mutations.
- A bounded in-memory limiter tracks account, socket IP and global attempts. Password work is bounded. Restart resets limits, and multiple instances would require a shared strategy. Reverse-proxy addresses are not trusted automatically.
- TanStack Query manages server-backed session state. React Hook Form and Zod validate the existing sign-in form. Protected routes reuse the sidebar and show a minimal workspace. Sign-out revokes the session. The development preview remains isolated. No CSS or motion definitions changed.
- API and setup instructions are in `docs/API.md` and `docs/DATABASE_SETUP.md`. README and AGENTS.md include the backend contract.

### Verification

- Rust was initially unavailable on PATH. An isolated Rust toolchain was installed for verification without changing the global PATH. Rust 1.100.1 was used with the included lockfile and a declared minimum of 1.88.
- The installed rust-web, rust-database, rust-web-security and supabase-postgres-best-practices skills and relevant bundled security guidance were read and used.
- Added SQLx, Axum, Tokio, Argon2 and supporting Rust security/configuration crates, plus TanStack Query, React Hook Form, Zod and its form resolver.
- `cargo check`, `cargo fmt --check`, and `cargo clippy --all-targets --locked -- -D warnings` passed. `cargo test --locked` passed nine database-independent tests. One PostgreSQL lifecycle test was ignored.
- `npm run typecheck` and `npm run lint` passed. Lint reported seven existing advisory warnings in Phase 1 components.
- No browser automation, frontend build, development server, live database connection, migration or provisioning was run.

### Setup and deferred verification

- Database connectivity, migrations and owner provisioning remain unexecuted. No Supabase credentials were supplied or used.
- The ignored PostgreSQL test requires an explicitly designated fresh local `hsi_test_*` database. End-to-end sign-in and visual behavior remain unverified until the owner configures and runs the application.
- Follow the database setup guide to configure verified TLS, bootstrap the restricted role, review and apply migrations and grants, and provision the owner. Phase 3 requires that setup and authentication verification before business operations are connected.

## Phase 2.1 — Guided database setup

The `setup_database` Rust command guides Session pooler configuration, verifies TLS and target identity, checks the restricted role, and runs the existing SQLx migration and owner provisioning routines. It applies the existing runtime grants and verifies the restricted connection and schema.

The command preserves working credentials and existing owners. Password changes require explicit confirmation for an existing role. Generated credentials are staged in an ignored recovery file. Administrative and runtime settings remain separate, and Git tracking is checked before secret writes.

The utility derives PostgreSQL SCRAM-SHA-256 verifiers locally and establishes transaction-local logging protections before sending a verifier. It refuses transaction sampling and stops if logging protections cannot be established. External provider logging remains an administrative consideration.

No live Supabase connection, migration, password change, grant or owner provisioning was performed during implementation. Setup against the owner's project and end-to-end authentication remain unverified. See [Database setup](DATABASE_SETUP.md) for the guided workflow.

Local Rust formatting, all-target compilation and Clippy with warnings denied passed. Twelve database-independent tests passed, including SCRAM derivation, private-value validation and pooler URL validation. The PostgreSQL lifecycle test remains ignored until a disposable local database is explicitly configured. Live setup and Supavisor compatibility remain unverified.

## Phase 4 — Dashboard, expenses, reports and settings

The dashboard uses authenticated financial summaries, revenue buckets, ranked historical sales and recent sale links. Expenses support creation, editing, filtering and reasoned voids. Reports provide period financial and product performance views, current inventory valuation and CSV exports. Settings persist business and receipt preferences, use the existing password-change flow and retain local appearance preferences.

The new migration is `20261218000400_financial_workspace.sql`. It adds expenses and singleton settings and preserves receipt presentation snapshots for new completed sales. Existing receipts use the migration’s legacy fallback. The runtime grants are updated through the migration command.

Financial totals recognize completed sales by completion date in Asia/Manila. Pending, cancelled and voided sales are excluded from current totals. COGS uses historical unit costs; gross profit is revenue less COGS and net profit deducts active operating expenses. Product revenue allocates each discounted sale proportionally to line subtotals in cents, distributing residual cents by largest remainder and then product ID. Inventory value uses current on-hand stock and average cost, including archived stock and reservations. Missing costs mark valuation incomplete. Recorded opening and restock purchase costs are shown separately from operating expenses. Capital recovery percentage remains unavailable without recorded initial capital.

Live migrations, database lifecycle checks and visual owner verification remain pending. No live database operations were performed during implementation.

Local verification passed Rust formatting, locked compilation and all-target Clippy with warnings denied. The library and binary harnesses passed 27 tests. Two HTTP tests passed through a temporary local harness using a lazy pool. The full `cargo test --locked` invocation encountered Windows access denial when replacing the application executable, so the harnesses were run separately. The opt-in PostgreSQL lifecycle and financial reconciliation test was not run.

Frontend typecheck, lint, six unit tests and production build passed. Lint reports eight existing advisory warnings and Vite reports a chunk above 500 kB. Browser and responsive visual verification remain pending.

## Preserved future scope

### Phase 2
Rust, Axum, Tokio and SQLx foundation, REST API, Supabase PostgreSQL, migrations and constraints, single-owner provisioning, Argon2id, server-side sessions, CSRF protection, CORS and secure cookies, protected frontend routes and real authentication integration.

## Phase 3 — Products, inventory, sales and receipts

Source includes product creation, editing, archive and restore, private image management, server-side catalog filters, stock receipts and adjustments, movement history and inventory summaries. Products with reservations cannot be archived. Available stock is on hand less reserved stock. Active products with positive available stock are Available; those with zero available stock are Out of stock. Archived products display Archived. The summary counts active products, available units and active out-of-stock products.

Costs use PostgreSQL NUMERIC and Rust Decimal. Incoming units use the weighted average of existing inventory value and incoming purchase value, rounded to eight decimal places using midpoint-away-from-zero. Payable values use two decimal places. Stock-out uses current average cost. A void restores units at the original sale cost and recalculates the weighted average against current stock.

Pending sales reserve units and may be edited or cancelled. Completion consumes the reservation and deducts stock once. A pending sale retains its quoted selling prices until edited; editing refreshes the quote. Completion freezes current unit cost. Voiding requires a reason, preserves the receipt reference and excludes the sale from completed totals. Creation, completion and void requests use persisted idempotency keys.

Receipts are backend-generated PDF sales acknowledgments using immutable sale snapshots and the bundled OFL-licensed Geist font. Voided receipts are marked. They support preview, download and browser printing. Payment methods are recorded manually without external payment processing.

Migrations and runtime grants are prepared for owner execution. Private Storage requires the owner to configure the bucket and backend key. Live Supabase migrations, Storage operations, concurrency and visual verification remain pending. See [database setup](DATABASE_SETUP.md) and [API](API.md).

Local verification passed Rust formatting, locked compilation, Clippy and database-independent tests, including PDF rendering, image validation, decimal calculations and unauthenticated route checks. Frontend typecheck, lint, unit tests and production build passed. ESLint reports advisory Fast Refresh and TanStack warnings, and Vite reports a large chunk. PostgreSQL lifecycle and concurrent reservation tests are opt-in and were not run. No live setup or database changes were performed.

### Inventory status simplification

Removed the low-stock threshold from product forms, API contracts and inventory calculations. The new migration removes the obsolete column. Live Supabase migration remains pending owner execution.

Rust formatting, locked compilation, Clippy and tests passed (25 passed, two database tests ignored). Frontend typecheck, lint, unit tests and build passed. Existing lint warnings and the Vite large-chunk warning remain. The database-backed summary and lifecycle tests were not run.

M04 adds an editorial C05.2 variant for the inventory card. Frontend typecheck, lint, unit tests and build passed. Lint retains eight existing warnings and Vite reports a large chunk. The browser preview timed out, leaving visual theme and responsive verification pending.

### Phase 5
Integration, security, accessibility, responsive, financial accuracy and data integrity reviews, animation audit, development fixture isolation and deployment preparation.


## Permanent product deletion

Unused products may be deleted with their inventory-only movements, including opening stock, restocks and adjustments. Sale references, reservations and protected movements block deletion. The transaction preserves opening and restock purchase amounts and timestamps in `hsi.deleted_product_purchases`, queues image cleanup and removes the product. Reports sum retained purchases alongside current movements. Revenue, COGS and expenses remain unchanged.

The new migration `20261218000500_product_deletion_accounting.sql` provides the accounting table and a narrowly scoped security-definer deletion function. Runtime grants allow function execution and accounting reads. Direct product deletion is revoked. See [database setup](DATABASE_SETUP.md) for the owner-run command.

Rust formatting, locked compilation, all-target Clippy and `cargo test --locked` passed. The database lifecycle tests remain ignored pending an explicitly designated disposable database. Frontend typecheck, lint, six unit tests and build passed with eight existing lint warnings and a Vite bundle-size warning. No live migration or Storage operation was performed.

## Frontend motion stabilization

Kept metric containers stable across loading, limited entrances to initial presentation, retained previous query results with refresh notices, and used stable record IDs for table rows. Chart drawing and numeric interpolation respect reduced motion. Product image containment, existing dialogs and business calculations remain unchanged.

Frontend typecheck, lint, eight unit tests and production build passed. Lint retains eight existing advisory warnings and Vite reports a large chunk. Lifecycle decisions have focused unit coverage. Visual checks for keyboard navigation, touch, reduced motion, themes and responsive layouts remain pending. No browser automation, server or database operations were run.

## Global coordinated motion

Added route-local readiness coordination inside the persistent shell. The header and toolbar use initial placeholders, cards and sections reveal in overlapping stages, and cached data remains visible during refresh. Products retain their square image stage and actions. Sign-in uses a short form sequence while keeping controls usable. Settings and secondary queries resolve independently.

Frontend typecheck, lint, nine unit tests and production build passed. Eight existing lint advisories and the Vite large-chunk warning remain. Lifecycle and timing decisions have unit coverage. Manual visual checks for responsive layouts, keyboard focus, touch, themes and reduced motion remain pending. No browser automation, servers or database operations were run.

## Thermal Receipt V1

Receipt PDFs use 80 mm paper with 5 mm margins, measured Geist text and aligned
amounts. Pages are sized to their content up to 238 mm, with longer receipts
paginated at item boundaries where practical. The embedded monochrome logo is
derived from the current website artwork. See
[artwork instructions](../backend/assets/receipt/README.md).

The authenticated PDF endpoint and historical values remain unchanged.
Preview, print and download use the same PDF. Select 80 mm receipt paper in
the printer dialog when required by the driver.

Rust formatting, check, Clippy and tests passed, with two database tests
ignored. Frontend typecheck, lint, 15 tests and build passed with eight existing
lint advisories and the Vite chunk-size warning. Synthetic short and long
PDFs were rendered and inspected locally. Physical printer and browser-viewer
verification remain pending.

## Modal backdrop compatibility

Base UI treats page dialogs as nested beneath the navigation dialog root in AppShell and suppresses their backdrops by default. The shared dialog now explicitly renders its backdrop. Navigation uses the same viewport backdrop styling. A server-rendered composition test verifies one backdrop and a popup under a closed parent root using an inline portal adapter.

Frontend typecheck, lint, 15 unit tests and production build passed. Eight existing lint advisories and the Vite large-chunk warning remain. Live visual checks of focus, blur and responsive behavior remain pending. No browser automation or database operations were run.

## Receipt Studio V2

The receipt dialog displays a native, scrollable 80 mm paper preview using authenticated historical receipt data. PDF and PNG exports use the same measured backend page layout, embedded Geist typography and monochrome HSI artwork. The preview uses the same values and ordering, with browser font metrics and wrapping that can differ slightly from the PDF. It remains white in either theme.

PDF pages grow with their content up to 238 mm. PNG export rasterizes the measured pages at approximately 300 DPI and splits exceptionally long receipts into numbered parts of up to four pages. Printing opens the authenticated receipt PDF in an isolated frame, with an Open PDF fallback for viewers that require their own print control. See [API](API.md) for export limits and printer settings.

The PNG renderer uses `rusttype`, already present in the lockfile through genpdf, as a direct dependency to rasterize the same font metrics. Rust formatting, locked check, all-target Clippy and tests passed with two database tests ignored. Frontend typecheck, lint, 19 unit tests and build passed. Eight existing lint advisories and the Vite chunk-size warning remain. Synthetic PDF and PNG samples were inspected locally. Browser, physical printer and live database verification were not performed.

## Receipt V3.1 — Airy Editorial

Refined the native preview and shared PDF/PNG layout with a 20 mm centered logo, compact references, a Scent Purchases heading, inline volumes and wider spacing between items. The preview scales proportionally up to 400 px. Exports and printing retain 80 mm paper, with 4.5 mm side margins to accommodate more complete reference rows. Long references and names wrap without truncation. Geist regular and bold provide the available weight hierarchy. Screen font metrics and line breaks can differ slightly from the measured exports.

Rust formatting, locked check, all-target Clippy and tests passed with two database tests ignored. Frontend typecheck, lint, 20 unit tests and build passed with eight existing lint advisories and the Vite chunk-size warning. Synthetic short and long PDF/PNG samples were inspected locally. Browser layout and physical printer checks remain manual. No database operations were performed.

## Phase 5 — Public Scent Guide V1

The public homepage, catalog and slug-based detail pages share editorial cards, a five-position weather meter, theme controls and restrained motion. The protected Scent Guides workspace manages drafts, previews, publication, ordered notes and recommendations. Products remain the source of truth for prices, images and reservation-aware availability.

The new migration adds five guide-owned tables and an optional inquiry URL on business settings. The Rust API returns explicit public projections and proxies private product images only after checking publication and active status. Public responses are not cached. Owner mutations retain session, CSRF and version checks. See [API](API.md) and [database setup](DATABASE_SETUP.md) for routes and owner migration steps.

The migration was not applied during implementation. Live Supabase, browser layout, keyboard interaction and deployment routing remain for owner verification.

Rust formatting, locked check, all-target Clippy and tests passed with 39 tests passing and two disposable-database tests ignored. The opt-in business test includes guide lifecycle coverage. Frontend typecheck, lint, 23 unit tests and build passed. Eight existing lint advisories and the Vite chunk-size warning remain. No database operations or browser automation were performed.

## Bulk Scent Guide Import V1

The protected Scent Guides workspace includes a create-only JSON import. The bundled editable document is `frontend/src/features/scents/data/hsi-scent-guide-template.json`. It uses schema version 1 and includes eight guides, with Myself and the `myself` slug. Loading the template performs no writes.

The owner opens **Scent Guides → Import JSON**, loads the HSI template, previews the matches, resolves any ambiguous or unmatched products, and imports selected ready guides. Review the resulting drafts and publish them through the existing workflow. For a custom document, paste or open a JSON file in the same workspace and preview it first.

Owner-session and CSRF protection apply to `POST /api/v1/scent-guides/import/preview` and `POST /api/v1/scent-guides/import/commit`. Preview is read-only. Version 1 accepts 1–100 guides and a 1 MB request body. The server validates slugs, required descriptions and profile, up to 12 unique notes, approved occasions, weather positions 1–5, display order and up to 20 distinct related slugs.

Matching uses normalized exact names of active inventory products. Ambiguous matches require a manual selection. Existing guides remain untouched, and conflicting slugs or duplicate targets prevent creation. Commit revalidates the reviewed mappings, locks selected products and creates drafts in one transaction. Related slugs resolve to existing guides or guides created in the same batch. Missing optional references produce warnings. Repeated requests with the same key are safe. Inventory, sales and publication status remain unchanged. No migration is required.

Rust formatting, locked check, all-target Clippy and tests passed with 41 tests passing and two disposable-database tests ignored. Frontend typecheck, lint, 25 unit tests and build passed with eight existing lint advisories and the Vite chunk-size warning. Transactional import, repeated submission and CSRF integration coverage remains in the opt-in disposable-database test. No live guides or database changes were made during verification.

## Bulk Scent Guide Import V1.1 — Commit Failure Fix

The reported commit returned 503 after a successful preview. Source inspection confirms that the shared database error mapper and the 20-second request guard both returned 503. The old commit also issued sequential per-guide and per-relation queries. The actual production SQLSTATE or timeout remains unconfirmed without the corresponding runtime logs. Repository grants cover the import, including column-level UPDATE for product row locks.

The import now batches inserts for guides and their relationships in one transaction, retains product locks and the idempotency claim, and classifies SQL errors by SQLSTATE. Import responses include an `x-request-id` for correlation with stage timings and sanitized server diagnostics. Conflicts require revalidation; availability failures preserve the reviewed request and retry key. A repeated committed request reports that it was already processed. Failed transactions roll back the claim and all writes.

### Read-only diagnosis

After restarting the backend with the updated code, retry the reviewed import and locate the response's request reference in backend logs. The last started stage and SQLSTATE identify a timeout, privilege failure or schema problem. No credentials or request bodies are logged. Run `backend/ops/diagnose-scent-guide-import.sql` in an authorized SQL session to inspect effective privileges. The script shows both the connected role and `hsi_app` when present. Product row locking requires SELECT and UPDATE on at least one column.

If the checks confirm grant drift, review pending migrations and use the existing authorized administrative configuration from `backend` with `cargo run --locked --bin migrate -- --apply`. This applies pending migrations and re-applies the repository's restricted runtime grants. Review the target and pending migrations first. The current grant script already grants the required privileges, so no new migration or grant changes are included. PostgreSQL grants take effect immediately. Restart the backend to load the code changes.

Open **Scent Guides → Import JSON → Load HSI Template → Preview Import → Import 8 Guides**, then review the drafts. Retry an availability failure in the same workspace to retain the key. Revalidate after a conflict. No live Supabase import or permission changes were performed during development.

Rust formatting, locked check, all-target Clippy and tests passed with 43 tests passing and two disposable-database tests ignored. Frontend typecheck, lint and 26 unit tests passed with eight existing lint advisories. The isolated body-limit test exercised the bundled commit payload. The opt-in database test covers eight drafts, relationships, replay and claim rollback, but was not run without a designated disposable database.

## Public Fragrance Experience V2.2

The desktop navigation overlays the home and collection photography at the top of the page. After 32 px of scrolling it transitions to the active theme's readable surface. Detail pages use the surface immediately. The scroll listener updates React state only when the threshold changes. Mobile uses a compact header and an accessible, dismissible navigation disclosure.

The collection opens with the existing forest campaign image and a link to the results. Search remains debounced and URL-backed. Occasion controls, availability and sorting update the existing query parameters and reset pagination. Active filters can be removed individually. Previous results remain visible with an updating message during requests.

Fragrance cards emphasize complete product photographs, identity, price and notes. The profile separates the image and identity from scent character, numbered notes, occasions, weather suitability and the full description. The footer provides collection navigation and a safe inquiry link when configured. Owner sign-in remains available at its direct route.

Public layout, spacing, typography, surfaces and ordinary interactions use Tailwind utilities. The remaining scent stylesheet supports owner previews and guide management. Motion handles the navigation indicator, disclosures, weather position and brief entrances. Reduced-motion preferences disable or shorten these effects. Smaller screens stack the image and text, with filter controls in a disclosure and the product grid adapting to available width.

Frontend typecheck, lint, all 34 unit tests and the production build passed. Eight existing lint warnings and the Vite chunk-size warning remain. The browser could not connect to the local preview, so visual checks at the requested viewport sizes and in both themes remain pending. No backend or database changes were required. No deployment or live data writes were performed.

## Public Scent Experience — Complete Redesign

The homepage uses the forest campaign photograph with a transparent desktop navigation overlay and a theme-aware surface after scrolling. Desktop fitting preserves the bottle within the observed composition. Smaller screens display the full landscape image above the copy. A dedicated portrait campaign asset is unavailable.

The collection has a compact typographic introduction, a search and sorting toolbar, occasion navigation and a mobile filter dialog. Collection links retain their filter URL when returning from a profile. Cards use an even grid and the profile places notes, occasions and weather beside the image, followed by editorial sections. The footer contains brand and Explore navigation without a Contact column.

Heading defaults now live in Tailwind's base layer so component utilities can set the public typography scale. Public layouts use responsive utilities and existing theme tokens. Motion provides brief entrances and navigation feedback with reduced-motion alternatives. Admin preview styles remain in the scent stylesheet.

Typecheck, lint, 34 unit tests and the production build passed. Eight existing lint warnings and the Vite chunk-size warning remain. Local Chrome screenshots with isolated fixtures were inspected for the desktop home, collection and profile. Mobile device metrics showed no horizontal overflow at 393 px. Complete interactive journeys, light theme and all requested widths remain unverified. No backend or database changes or deployment were performed.

## Scents Collection Hero and Grid

The collection uses the supplied 1672 × 941 graphite campaign PNG through the shared public hero. Home retains the forest asset. Desktop navigation overlays both heroes and transitions to its themed surface on scroll. At smaller widths the complete image sits above the copy.

Collection results retain explicit one-, two-, three- and four-column tracks at the existing breakpoints. A single result occupies the first standard track. The homepage featured layout remains separate. Filter changes preserve other URL parameters and reset pagination.

Typecheck, lint, 38 unit tests and the production build passed. Lint reported eight existing warnings and Vite reported its existing chunk-size warning. Responsive behavior was reviewed from source only. Browser and screenshot verification were intentionally omitted as requested.

## Public Hierarchy, Motion and Loading Refinement

Scent Character now groups short comma-separated attributes under a compact heading and preserves descriptive prose. About This Fragrance uses the same heading tier. Owner previews retain their existing presentation.

Public heroes load their local artwork independently of product requests. A graphite placeholder occupies the artwork area until it is ready, while navigation and hero copy remain usable. Homepage and collection grids use square, responsive card placeholders with matching text rows. The profile has a breadcrumb, image and information skeleton. Product images reserve square space, recognize cached images and show a fallback on failure.

Public entrances, filter disclosures and status messages use existing motion timing and reduced-motion preferences. Cached results remain visible during background requests, and collection filters retain previous results with an updating status. Missing profiles return the not-found view.

Frontend typecheck, lint, all 42 unit tests and the production build passed. Eight existing lint warnings and the Vite chunk-size warning remain. Responsive layouts, motion and loading behavior were reviewed from source only. Browser automation and screenshots were intentionally omitted. No backend or database changes, deployment or push were performed.

## Public Motion and Main Notes

Public Main Notes now uses an unordered list of names in their original order. The owner preview remains unchanged.

Public content reuses the owner’s PageMotion readiness latch and phased CSS entrances. The latch is keyed by pathname, so changing collection filters does not restart the hero or shell. Profile navigation uses the requested slug’s query. Static routes release immediately, and profiles release when their query settles, including errors. Image readiness remains independent.

Home and collection grids and profiles fade outgoing skeletons while content enters. Cached results remain available immediately. Reduced-motion preferences disable phased movement, stagger and decorative scaling. Navigation and footer remain outside the route entrance.

Frontend typecheck, lint, 45 unit tests and the production build passed. Eight existing lint warnings and the Vite chunk-size warning remain. Responsive behavior and motion were reviewed from source only. Browser automation and screenshots were omitted as requested. No backend or database changes, deployment or push were performed.
