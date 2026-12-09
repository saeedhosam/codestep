# Static learner catalog (staged rollout)

The learner can read the public catalog from a static host without sending a
Supabase key or touching the database. Studio publishing and the existing
Supabase-backed installs are unchanged.

- `/v1/catalog.json` lists course versions and summaries, not lesson source.
  It can be cached for five minutes.
- `/v1/courses/<slug>/v<version>.json` is a full, immutable course bundle. It
  can be cached for one year. Change the course version rather than replace a
  published file at an existing URL. Keep prior files available so clients
  with stale manifests can still download them.
- Static mode checks on launch and approximately every 30 minutes while open.
  Manual Refresh still works, cancels no work, and shares the in-flight guard
  with the timer. Course downloads and updates remain explicit. An offline or
  failed refresh does not remove installed/bundled lessons or last-seen cards.

## Local test

Use an explicit list of reviewed, publicly publishable source files. The
exporter does not query Supabase and refuses files without `published: true`.
The checked-in Rust Book is the current staging fixture; validate the
production input against the approved remote catalog before switching clients.

```sh
cargo run -p course-validate -- --check-cli courses/rust-the-book.json
python3 -m unittest discover -s packaging/catalog
python3 packaging/catalog/export_catalog.py --output packaging/catalog/public courses/rust-the-book.json
python3 -m http.server 8735 --bind 127.0.0.1 --directory packaging/catalog/public
```

Then, in another terminal:

```sh
CODESTEP_STATIC_CATALOG_URL=http://127.0.0.1:8735 cargo run -p codestep
CODESTEP_STATIC_CATALOG_URL=http://127.0.0.1:8735 cargo run -p codestep -- --download rust-the-book
```

The app reads `CODESTEP_STATIC_CATALOG_URL` at runtime (handy for staging) or
from the build environment (for distributing a binary with a default). With
neither set, the app uses the existing Supabase catalog and does not add
periodic requests there. A configured static origin never falls back to
Supabase automatically. Runtime configuration can be cleared to fall back
during staging; a binary with a baked-in static default can be run with
`CODESTEP_STATIC_CATALOG_URL` set to an empty string to opt out.

## Deploy and cut over later

1. Build the assets from the approved published snapshot and verify every
   manifest entry's payload and version. Seed the output with previously
   deployed versioned assets on subsequent publishes; keep that archive in
   durable storage. Run one publisher at a time. Cloudflare Workers Static
   Assets config and headers are under `packaging/catalog`; no Worker code,
   database credentials, or deploy-on-merge job is needed for this prototype.
2. Deploy the asset-only Worker to a staging URL. In `packaging/catalog`,
   run `npx wrangler deploy --dry-run` to check the config first. A trusted
   deployment operator can then run `npx wrangler deploy`. For CI, scope a
   deployment token to the existing Worker if possible and save it only in
   the deployment environment's GitHub secrets, never in the app or files.
   See [Cloudflare's permissions guide][permissions].
3. Verify the live manifest, versioned downloads, cache headers, and an actual
   client, then optionally add the new `catalog.codestep.org` hostname and set
   it in a release build. Keep the main website and DNS unrelated to this
   hostname unchanged.
4. Publish new static snapshots alongside the approved course publication
   process. Compare static and live Supabase content during the transition.
   Do **not** remove direct public Supabase catalog reads until existing
   installs have a supported upgrade path and the cutover is explicitly
   approved. A CDN by itself does not prevent clients from calling legacy
   public Supabase routes.

[permissions]: https://developers.cloudflare.com/workers/authorization/

## Git-connected Worker build

An existing `codestep-catalog` Worker can use Cloudflare Workers Builds
rather than manual file uploads. Connect only the CodeStep repository and set the
production branch to the reviewed catalog branch; leave preview builds off.
Use `packaging/catalog` as the root directory, then set:

- Build command: `python3 export_catalog.py --output public ../../courses/rust-the-book.json`
- Deploy command: `npx wrangler deploy`

The initial build exports the reviewed Rust Book v10. Before publishing v11,
make the archived v10 bundle part of the next build output so existing cached
manifests remain usable. This build does not read or modify Supabase. Verify the
Cloudflare endpoint before switching any app release to it.

Once the catalog PR is merged, move the Workers Builds production branch to
`main` before deleting the review branch. Limit build watch paths to the catalog
exporter/configuration and reviewed course inputs, so unrelated code changes
need not publish a new catalog.
