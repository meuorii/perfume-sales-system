# HSI

Private single-owner workspace for HSI Motivational Perfumes. Phase 1 provides the frontend foundation and Global Components V2.1.

## Local setup

Install Node.js 22.22+ and npm. From PowerShell at the project root

~~~powershell
Set-Location frontend
npm ci
npm run dev
~~~

Open the URL printed by Vite. The default route opens the sign-in presentation. Authentication is unavailable until Phase 2.

The development component workspace is at `/__preview`. Its shell navigation and fixtures are for development only. The production build excludes the preview route and fixtures.

## Verification

~~~powershell
npm run typecheck
npm run lint
npm run build
~~~

Run these commands from `frontend`. Use `npm run preview` to serve the production build locally.

Appearance defaults to Dark. Dark, Light and System preferences and the desktop sidebar collapse setting are stored locally. No credentials or business records are stored in the browser.

## References and documentation

- `references/components/` contains the published Hirael and Xevrion registry sources with their attribution.
- Original HSI logo and product photography were absent from the workspace. The UI uses the approved text wordmark and neutral missing-image presentation until supplied.
- Place supplied branding and product assets in `frontend/public/branding/` and `frontend/public/products/` when available. Update the shared branding or image props to use them.
- [Design system](docs/DESIGN_SYSTEM.md)
- [Implementation tracker](docs/IMPLEMENTATION.md)
- [Project instructions](AGENTS.md)

No backend, database connection or real authentication is configured in this phase.

