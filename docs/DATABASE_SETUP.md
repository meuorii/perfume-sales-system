# Guided Supabase setup

## Phase 3 owner setup

For an existing installation, back up the database and review the two new migrations in `backend/migrations`. In PowerShell, from the repository root, run the following only when authorized to apply them to the configured target.

~~~powershell
Set-Location backend
cargo run --locked --bin migrate -- --apply
~~~

The command uses the administrative connection in `.env.migration`, applies SQLx migrations and reapplies the restricted runtime grants to the existing `hsi_app` role. It does not provision or rotate the owner. For a first installation use the guided `setup_database` command below.

In the Supabase dashboard create a private bucket named `product-images`. Restrict allowed MIME types to JPEG, PNG and WebP and the file size to 5 MB. Keep the bucket private. Add the following placeholders to the private backend `.env` and replace them locally with the project URL and server-side secret key.

~~~dotenv
SUPABASE_STORAGE_URL=https://PROJECT_REF.supabase.co
SUPABASE_STORAGE_KEY=SERVER_SECRET_KEY
~~~

The server key bypasses Storage policies and must stay on the backend. Never use a Vite-prefixed variable for it or commit it. The Rust API proxies authenticated image reads and validates and re-encodes uploads. The application queues unused objects for cleanup and retries hourly after a one-hour grace period. An authenticated, CSRF-protected `POST /api/v1/storage/retry-cleanup` also retries eligible entries. Review the queue and Storage dashboard if cleanup repeatedly fails. No bucket or key is created by the application.

See Supabase's [private bucket access](https://supabase.com/docs/guides/storage/buckets/fundamentals) and [authenticated downloads](https://supabase.com/docs/guides/storage/serving/downloads).

Start the backend with `cargo run --locked --bin hsi-backend` from `backend`. In a separate terminal run `npm run dev` from `frontend`. Verify product images, stock changes, sale transitions and PDF printing in the authorized environment.

The setup utility uses the existing Supabase project and Session pooler. It requires Rust, Cargo and Git. PostgreSQL CLI tools and a local database are unnecessary.

## Run setup

From the repository root in PowerShell

~~~powershell
Set-Location backend
cargo run --locked --bin setup_database
~~~

In the Supabase Connect panel, select Session pooler on port 5432. Copy its PostgreSQL URI for the postgres role. Paste it at the hidden prompt. The utility accepts the [YOUR-PASSWORD] placeholder and asks for the original database password without echoing it. Never use the transaction pooler on port 6543.

The utility checks for the CA at ~/.hsi/certs/prod-ca-2021.crt on Windows. If absent, it asks for a trusted CA path or uses the TLS library's built-in trust roots when you press Enter. The connection always requires certificate and hostname verification. Obtain the correct CA from the project's database SSL settings when needed.

Review the sanitized host and project reference. Type the project reference to authorize setup. The utility checks the existing hsi_app role, reuses a working local runtime credential, applies SQLx migrations and the restricted grants, verifies the runtime connection and schema, and creates the owner only when no owner exists. Enter the owner email and a matching 15–128 character password at the prompts.

For an existing role without a verified local credential, setup asks for the exact confirmation ROTATE hsi_app before changing its password. This can interrupt clients using that role. Elevated role attributes, memberships, ownership or excessive HSI privileges cause setup to stop for review. Existing owners are never replaced.

## Private configuration and recovery

Setup checks that backend/.env, backend/.env.migration and temporary recovery files are ignored and untracked by Git before writing credentials. Runtime credentials and the generated CSRF secret go in .env. Administrative credentials go in .env.migration. Existing settings are preserved. Keep these files private and exclude the administrative file from deployed environments.

Password changes are staged in .env.setup-pending before the database change. If setup stops, rerun the same command. It checks the staged credential before attempting another change. Keep the recovery file until setup succeeds or an administrator has reviewed it. A stale .env.setup-lock can be removed after confirming no setup process is running. Clear conflicting DATABASE_URL, MIGRATION_DATABASE_URL, CSRF_SECRET and DATABASE_SSL_ROOT_CERT shell overrides before running setup.

Supavisor can briefly cache an old verifier after rotation. Setup uses bounded retries. If authentication still fails, rerun after the cache has refreshed. Avoid repeated password changes. A different recovery file is retained for review when an existing credential works.

## Password protection

Generated runtime passwords contain 256 random bits encoded as ASCII. The utility derives a PostgreSQL SCRAM-SHA-256 verifier using PBKDF2-HMAC-SHA-256, a random 16-byte salt and 4096 iterations. PostgreSQL accepts the precomputed verifier in ALTER ROLE. The plaintext password never enters SQL.

Setup checks effective settings and uses individual transaction-local changes for statement and error logging, pgAudit and statement statistics where needed. It verifies the protections before sending the verifier. A rejected setting reports its name and SQLSTATE without database error text. Transaction sampling must be off. Duration sampling is disabled only if it could log statements. The password statement has no bind parameters, so parameter-length controls are unnecessary. Duration-only logging does not include statement text. Settings revert on commit or rollback. Database administrators should review external logging systems. Verifiers remain sensitive.

The previous bundled operation could fail on managed-role restrictions without identifying the setting. In particular, `log_min_duration_sample` is not in Supabase's documented reserved-setting list. Setup attempts to change it only when both its threshold and sample rate enable statement sampling. `log_parameter_max_length_on_error` and `log_parameter_max_length` are no longer changed because the credential statement has no bind values. The original failure does not establish which setting was rejected.

References [PostgreSQL SCRAM format](https://www.postgresql.org/docs/current/catalog-pg-authid.html), [Supabase credential logging guidance](https://supabase.com/kb/troubleshooting/provisioning-credentials-without-log-exposure), [configurable settings](https://supabase.com/docs/guides/database/custom-postgres-config), [connection modes](https://supabase.com/docs/guides/database/connecting-to-postgres), and [Supavisor password caching](https://supabase.com/kb/troubleshooting/supavisor-error-password-authentication-failed-after-password-rotation).

## Start HSI

After setup reports verification, start the backend from backend

~~~powershell
cargo run --locked --bin hsi-backend
~~~

In another terminal, from the repository root

~~~powershell
Set-Location frontend
npm ci
npm run dev
~~~

Open http://localhost:5173 and sign in. The /api/v1/ready endpoint checks database and schema availability.

## Troubleshooting

- TLS failure — verify the Session pooler hostname and CA. Keep certificate verification enabled.
- Authentication failure — check the original database password and project reference. The utility never prints credentials.
- Role or permission failure — review the existing hsi_app role and administrative privileges. Setup leaves unrelated roles and schemas unchanged.
- Migration failure — review the existing migration history before rerunning. Applied migrations remain in place.
- Audit configuration rejection — ask the database administrator to review logging settings. Setup does not change server-wide logging.
- Setup interruption — rerun with the recovery file intact. If the lock is stale, confirm no setup process is running before removing it.

The optional PostgreSQL lifecycle test requires a fresh disposable local hsi_test_* database and an explicit TEST_DATABASE_URL. It is ignored by default. Never point it at Supabase.

## Inventory status migration

After reviewing the migration and taking an appropriate backup, run from the backend directory with the administrative environment configured.

~~~powershell
cargo run --locked --bin migrate -- --apply
~~~

The migration removes the obsolete low-stock column with RESTRICT. If external objects depend on it, review those dependencies before retrying. Previously applied migrations remain unchanged.


## Phase 4 owner setup

Stop the backend, back up important data and review the configured administrative database target before applying the migration. From `backend`, run

~~~powershell
cargo run --locked --bin migrate -- --apply
~~~

This applies the versioned financial workspace migration and restricted runtime grants using the existing administrative configuration. Start the backend in that directory with `cargo run --locked --bin hsi-backend`. From the project root, start the frontend with `Set-Location frontend` followed by `npm run dev`.

Sign in and verify dashboard totals and date ranges, expense creation/editing/voiding, report totals and CSV downloads, and business/receipt settings. Check that an existing receipt retains its presentation and that a newly completed sale uses the updated settings. Verify password changes only when prepared to sign in again. The migration and live checks require owner authorization.


## Product deletion setup

Review and back up the configured target, then run from `backend` with the administrative environment configured.

~~~powershell
cargo run --locked --bin migrate -- --apply
~~~

Migration `20261218000500_product_deletion_accounting.sql` adds the purchase accounting record and restricted deletion function. The grants workflow permits execution of that function and reading retained purchase totals, and revokes direct product DELETE. Restart the backend after applying. Owner authorization is required.

## Phase 5 owner setup

Back up the database and review the configured administrative target. Stop the backend before applying the migration. From `backend`, with the existing administrative environment configured, run

~~~powershell
cargo run --locked --bin migrate -- --apply
~~~

Migration `20261218000600_public_scent_guide.sql` adds guide, note, occasion, occasion-assignment and related-guide tables, plus an optional inquiry URL on business settings. It seeds only the four approved occasions. The migration workflow applies the restricted runtime grants. Existing products remain private until a guide is explicitly published. Product deletion requires deleting its guide first.

Restart the backend with `cargo run --locked --bin hsi-backend`. From `frontend`, run `npm ci` if needed, then `npm run dev`. Sign in at `/login`, open **Scent Guides**, link an active product with an image, and enter the descriptions, profile, notes, occasions and weather rating. Preview the draft, then publish. Unpublish to edit privately. Configure the optional Facebook or Messenger destination in **Settings**.

Weather positions run from 1 Cold Weather, 2 Cool Weather, 3 Versatile, 4 Warm Weather to 5 Hot Weather. Ratings are owner-entered. Public images are proxied from private Storage only while the linked guide is published and the product active, with no-store responses. Public availability subtracts reservations. No Storage keys or administrative settings are returned.

For public hosting, serve the frontend entry point for `/`, `/scents`, `/scents/:slug` and the admin client routes on refresh. Proxy `/api/*` to Rust on the same origin and keep API routes out of the SPA fallback. Configure the existing trusted origin and secure cookies for the deployment. Migration and deployment require explicit owner action.
