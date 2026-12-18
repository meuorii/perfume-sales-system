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
| GET | /sales/{id}/receipt, /sales/{id}/receipt.pdf | Receipt metadata and authenticated PDF |
| POST | /storage/retry-cleanup | Retry eligible unreferenced image cleanup |

Product search accepts `search`, `status` (active, archived, all) and `stock` (available, out; both select active products). Movement filters include `product`, `kind`, `from` and `to`. Sales accept `search`, `status`, `payment`, `from` and `to`.

Product creation takes `{key, product:{name,volumeMl,sellingPrice}, initialStock,unitCost}`. Updates take `{version,product}`. The inventory summary returns `activeProducts`, `availableStock`, `outOfStock` and `inventoryValue`. Available stock is on-hand stock minus reservations. Active products are available when this is positive and out of stock when it is zero. Archived products retain their archived status and are excluded from the summary. Restock takes `{key,quantity,unitCost,notes}`; adjustment takes `{key,direction,reason,quantity,notes,unitCost}`. Keys are UUIDs. Adjustment direction is in or out. Reasons are physical_count, other, damaged or lost, with notes required for other.

Sale creation takes `{key,complete,draft}`. A draft contains `items:[{productId,quantity}]`, `discount`, `paymentMethod` (cash, gcash, bank), `amountReceived` and `paymentReference`. A pending edit takes `{version,draft}`. Completion and void take `{key,amountReceived,reason}` with nullable optional values. Cancellation has no body. Retry identical requests with the same key. Conflicting key reuse and invalid transitions return 409, including `INSUFFICIENT_STOCK` when applicable. Validation errors return 422.
