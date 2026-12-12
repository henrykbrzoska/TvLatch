# TvLatch – web panel (`tvlatch-web`)

Angular 22 + Material 3 PWA. A client of the TV agent API and the functional
reference for the other clients (`pc/`, `mobile/`).

```bat
npm ci
npm run dev     # http://127.0.0.1:4200
npm run build   # dist/
```

Start the test agent first (`cargo run -p tvlatch-agent --bin tvlatch-agent-test`
in the repo root) or point the panel at a real TV via the address field in the
header (stored in `localStorage` as `tvlatch.apiBase`).

## Structure

- `src/tv.service.ts` — API client: address, token, all endpoints.
- `src/api-types.ts` — API types (mirror of `core/src/model.rs`).
- `src/app.ts`, `src/app.routes.ts` — shell and routing.
- `src/pages/` — `pair`, `status` (hides Lock now while the TV is locked; shows the lock and Status check), `apps`, `schedules`, `journal` (event log).
- `src/manifest.webmanifest`, `src/icons/` — PWA metadata.
