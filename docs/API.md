# HSI API v1

The browser uses relative /api/v1 paths. In development Vite proxies them to Rust. In production, serve the frontend and proxy /api to Rust under the same HTTPS origin. Set APP_ORIGIN to that exact browser-facing origin. There is no permissive CORS policy.

## Endpoints

| Method and path | Authentication and CSRF | Request | Success |
| --- | --- | --- | --- |
| GET /api/v1/health | Public | None | 200 {"status":"ok"} |
| GET /api/v1/ready | Public | None | 200 {"status":"ready"} after a bounded database and schema check |
| POST /api/v1/auth/login | Exact Origin, JSON | {"email":"owner@example.com","password":"…"} | 200 session response and Set-Cookie |
| GET /api/v1/auth/session | Session cookie | None | 200 session response |
| POST /api/v1/auth/logout | Exact Origin, session-bound CSRF header for a valid session | No body | 204, revoked session and expired cookie |
| POST /api/v1/auth/change-password | Exact Origin, session cookie and CSRF header | {"currentPassword":"…","newPassword":"…"} | 204, all sessions revoked and cookie expired |

A session response contains user with id, email and nullable displayName, plus csrfToken. Example values in documentation are placeholders. Raw session tokens are never returned in JSON.

## Lifecycle

Login always creates a fresh opaque token. Only its SHA-256 digest is stored in PostgreSQL. The HttpOnly hsi_session cookie uses Path=/ and SameSite=Lax, has no Domain attribute, and is Secure in production. Its Max-Age matches the configured fixed lifetime, normally 24 hours. Database expiration, revocation and owner activity are authoritative.

Keep csrfToken in memory. Send it as X-CSRF-Token for authenticated mutations. The server verifies a session-specific HMAC and validates the Origin for unsafe methods. Login requires JSON and the exact trusted Origin. Logout clears the cookie even when the session has already expired or been revoked. Password change requires the current password and forces a new sign-in on success.

## Errors

Errors use {"error":{"code":"…","message":"…"}}. Optional fieldErrors may be included when available.

| Status | Codes and meaning |
| --- | --- |
| 400 | INVALID_REQUEST for malformed or unsupported JSON |
| 401 | INVALID_CREDENTIALS or UNAUTHENTICATED |
| 403 | FORBIDDEN for an untrusted origin, or CSRF_INVALID for an invalid token |
| 422 | VALIDATION_ERROR for invalid input |
| 429 | RATE_LIMITED, with Retry-After in seconds |
| 503 | DATABASE_UNAVAILABLE for unavailable dependencies or timeout |
| 500 | INTERNAL_ERROR for unexpected security operations |

Health remains available when PostgreSQL is unavailable. Readiness returns 503 when its required checks fail. Authentication errors do not reveal whether the owner email exists. API responses are marked no-store.

## Phase 3

All routes below require the owner session. Mutations also require the exact Origin and `X-CSRF-Token`. Decimal amounts are strings in PHP. Dates in filters use Asia/Manila and timestamps are UTC. Pagination accepts `page` and `limit` (1–100).

| Method | Path under /api/v1 | Purpose |
| --- | --- | --- |
| GET, POST | /products | Search and create products |
| GET, PATCH | /products/{id} | Read and update product metadata using its version |
| POST | /products/{id}/archive, /products/{id}/restore | Change archive status |
| POST | /products/{id}/restock, /products/{id}/adjustments | Receive or adjust stock |
| GET | /stock-movements, /inventory/summary | Movement history and inventory totals |
| POST, GET, DELETE | /products/{id}/image | Upload raw image bytes with their MIME type, proxy read or remove |
| GET, POST | /sales | Search or create a pending or completed sale |
| GET, PATCH | /sales/{id} | Read or edit a pending sale |
| POST | /sales/{id}/complete, /sales/{id}/cancel, /sales/{id}/void | Transition a sale |
| GET | /sales/{id}/receipt, /sales/{id}/receipt.pdf, /sales/{id}/receipt.png | Receipt metadata and authenticated PDF or PNG |
| POST | /storage/retry-cleanup | Retry eligible unreferenced image cleanup |

Product search accepts `search`, `status` (active, archived, all) and `stock` (available, out; both select active products). Movement filters include `product`, `kind`, `from` and `to`. Sales accept `search`, `status`, `payment`, `from` and `to`.

Product creation takes `{key, product:{name,volumeMl,sellingPrice}, initialStock,unitCost}`. Updates take `{version,product}`. The inventory summary returns `activeProducts`, `availableStock`, `outOfStock` and `inventoryValue`. Available stock is on-hand stock minus reservations. Active products are available when this is positive and out of stock when it is zero. Archived products retain their archived status and are excluded from the summary. Restock takes `{key,quantity,unitCost,notes}`; adjustment takes `{key,direction,reason,quantity,notes,unitCost}`. Keys are UUIDs. Adjustment direction is in or out. Reasons are physical_count, other, damaged or lost, with notes required for other.

Sale creation takes `{key,complete,draft}`. A draft contains `items:[{productId,quantity}]`, `discount`, `paymentMethod` (cash, gcash, bank), `amountReceived` and `paymentReference`. A pending edit takes `{version,draft}`. Completion and void take `{key,amountReceived,reason}` with nullable optional values. Cancellation has no body. Retry identical requests with the same key. Conflicting key reuse and invalid transitions return 409, including `INSUFFICIENT_STOCK` when applicable. Validation errors return 422.


## Phase 4

All endpoints require the owner session. Mutations also require the trusted Origin and session CSRF token. Monetary values are decimal strings. Periods use inclusive `from` and `to` dates in Asia/Manila, with an exclusive next-day boundary internally. The maximum range is 3,660 days. Paginated endpoints accept `page` and `limit`.

| Method | Path under /api/v1 | Purpose |
| --- | --- | --- |
| GET | /dashboard/summary | Revenue, COGS, profit, expenses, sales count, current available stock and recorded purchase spend |
| GET | /dashboard/revenue | Daily buckets, or monthly for ranges over 90 days |
| GET | /dashboard/best-sellers | Five products ranked by units sold |
| GET | /dashboard/recent-sales | Five recent sales in the selected creation-date range |
| GET, POST | /expenses | Filter history or create with an idempotency key |
| GET, PATCH | /expenses/{id} | Read or edit an active expense with its version |
| POST | /expenses/{id}/void | Void with version and reason |
| GET | /reports/financial, /reports/products, /reports/inventory | Financial summary, paginated product performance and current inventory |
| GET | /reports/financial.csv, /reports/products.csv | Download period CSV exports |
| GET, PATCH | /settings/business, /settings/receipts | Read or update versioned business and receipt settings |

Expense filters include `search`, `category`, `status`, `from` and `to`. Create takes `{key,expense:{description,category,amount,expenseDate,notes}}`; edit takes `{version,expense}`; void takes `{version,reason}`. Categories are packaging, marketing, supplies, transportation and other. Voided records remain in history and are excluded from totals. Product report sorting accepts `units`, `revenue`, `cogs`, `profit` or `name`. CSV text cells are escaped against spreadsheet formula interpretation. Product exports are limited to 10,000 rows.

Recognized revenue is the completed sale total after discounts. COGS uses historical unit costs and quantities. Product revenue is allocated proportionally in cents with deterministic largest-remainder distribution. Voids are excluded from current recognized totals for the original completion period. Inventory includes archived and reserved on-hand stock and reports completeness. Receipt display settings are snapshotted on completion. Account password changes use the existing authentication endpoint and invalidate the current session.


## Receipt exports

The authenticated receipt endpoints return historical sale and business snapshots for completed or voided sales. `GET /sales/{id}/receipt` returns the receipt data. `GET /sales/{id}/receipt.pdf` returns an inline 80 mm PDF. `GET /sales/{id}/receipt.png?part=1` returns an attachment with `Content-Type: image/png`, `Cache-Control: private, no-store` and an `X-Receipt-Parts` count. The part parameter defaults to 1. Request each part from 1 through the count for the complete image export. Invalid parts are rejected.

PNG output is rendered at approximately 300 DPI (945 pixels wide). Each part contains up to four measured PDF pages, approximately 11,300 pixels high at most. Two raster exports can run concurrently; excess requests receive a retryable rate-limit response. PNG parts preserve all content in order. PDF remains available for printing and sharing long receipts.

For thermal printing, select 80 mm paper, actual size or 100% scale, and disable browser headers and footers. Printer driver settings can vary.

## Permanent product deletion

`DELETE /api/v1/products/{id}` requires an owner session, trusted Origin and CSRF token. Success returns `{"ok":true}`. Products with any sale item, including pending, cancelled, completed and voided sales, or sale-related movements and other protected references return 409 `PRODUCT_HAS_HISTORY`. Active reservations return 409 `PRODUCT_HAS_RESERVATIONS`; resolve the pending sale first. Missing products return 404.

Eligible products may have stock, opening, restock and adjustment history. The transaction locks the product, removes inventory-only movements and the product, and queues its image for existing Storage cleanup. Opening and restock purchase amounts and original timestamps are retained in a minimal accounting table. Financial purchase expenditure continues to include these amounts in their original periods. Sales, COGS and expenses remain unchanged. Deleted inventory movements disappear from stock history.

## Phase 5 public scent guide

Public read-only endpoints under `/api/v1` require no session.

| Method | Path | Purpose |
| --- | --- | --- |
| GET | /public/scents | Published, active scents with bounded pagination |
| GET | /public/scents/{slug} | Scent detail and published, active recommendations |
| GET | /public/scents/{slug}/image | Proxy the authorized private product image |
| GET | /public/guide-info | Optional public inquiry destination |

Catalog parameters are `search` (up to 100 characters), `bestFor` (everyday, date-night, formal-events, evening), `availability` (all, available, out_of_stock), `sort` (name, price_asc, price_desc), `featured`, `page` and `limit` (1–50). Prices are decimal strings. Availability reflects stock after reservations. Public responses omit costs, quantities, storage keys and private settings. Images are checked against publication and archive status on every request and are served without caching.

The following endpoints require the owner session. Mutations also require the trusted Origin and session CSRF token.

| Method | Path | Purpose |
| --- | --- | --- |
| GET, POST | /scent-guides | List or create a draft |
| GET, PATCH, DELETE | /scent-guides/{id} | Read, update or delete a guide |
| POST | /scent-guides/{id}/publish, /scent-guides/{id}/unpublish | Change publication status |
| GET, PATCH | /settings/inquiry | Read or update the optional inquiry destination |

Guide changes use a version to prevent overwriting concurrent edits. Publishing requires an active product with an image, slug, descriptions, profile, at least one note and occasion, and a weather rating from 1 through 5. Deleting a guide leaves the inventory product intact.
