# HSI

Private single-owner workspace for HSI Motivational Perfumes. The application includes the frontend foundation, owner authentication, products, inventory, sales, PDF acknowledgments, financial dashboards, expenses, reports and settings.

## Local setup

Install Node.js 22.22+, npm and Rust 1.88+ with Cargo. On Windows, install the Visual Studio C++ build tools for the MSVC Rust toolchain. From PowerShell at the project root

~~~powershell
Set-Location backend
cargo run --locked --bin setup_database
~~~

Follow the hidden prompts for the Supabase Session pooler connection and database password. Review the target and create the owner account when prompted. The utility configures the private environment files, migrations and restricted grants. See [Database setup](docs/DATABASE_SETUP.md) for recovery and security details. PostgreSQL CLI tools are unnecessary.

Start the backend in its own terminal from `backend`

~~~powershell
cargo run --locked --bin hsi-backend
~~~

Start the frontend in another terminal from the project root

~~~powershell
Set-Location frontend
npm ci
npm run dev
~~~

Open http://localhost:5173 for the public scent guide. Use Owner sign in to access the private workspace. The Vite proxy forwards API requests to Rust.

## Public scent guide

After applying the Phase 5 migration with owner authorization, sign in and open **Scent Guides**. Create a guide linked to an existing active product, enter the editorial content and publish when ready. Products remain private until their guides are published. Configure an optional Facebook or Messenger destination in **Settings**.

See [Database setup](docs/DATABASE_SETUP.md#phase-5-owner-setup) for the migration and [API](docs/API.md#phase-5-public-scent-guide) for endpoints. Production hosting must serve the frontend entry point for client routes such as `/scents/:slug` and forward `/api/*` to the Rust API on the same origin.

The development component workspace is at `/__preview`. Its shell navigation and fixtures are for development only. The production build excludes the preview route and fixtures.

## Verification

~~~powershell
npm run typecheck
npm run lint
npm run test:unit
npm run build
~~~

Run these commands from `frontend`. From `backend`, run

~~~powershell
cargo fmt --check
cargo check --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
~~~

Appearance defaults to Dark. Dark, Light and System preferences and the desktop sidebar collapse setting are stored locally. No credentials or business records are stored in the browser.

## References and documentation

- `references/components/` contains the published Hirael and Xevrion registry sources with their attribution.
- Original HSI logo and product photography were absent from the workspace. The UI uses the approved text wordmark and neutral missing-image presentation until supplied.
- Place supplied branding and product assets in `frontend/public/branding/` and `frontend/public/products/` when available. Update the shared branding or image props to use them.
- [Design system](docs/DESIGN_SYSTEM.md)
- [Implementation tracker](docs/IMPLEMENTATION.md)
- [Project instructions](AGENTS.md)
- [API contract](docs/API.md)
- [Database setup](docs/DATABASE_SETUP.md)

For an existing installation, follow the [Phase 3 migration and private Storage instructions](docs/DATABASE_SETUP.md#phase-3-owner-setup) before starting the backend. For Phase 4, stop the backend, back up your data, review the configured target and run the [Phase 4 migration instructions](docs/DATABASE_SETUP.md#phase-4-owner-setup).

