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
