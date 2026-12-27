# ZeriusStudy

Cross-platform **pure Rust** study planner for **Windows**, **Android**, and **Web** (public read-only friend share links), built with **Dioxus 0.7** and backed by **Supabase** (Auth, Postgres with RLS, private Storage, and an Edge Function).

## Features

- **Account auth**: Register, sign in, automatic token refresh, and sign out via Supabase Auth (supports email-confirmation mode).
- **Subject classes**: Add/edit/delete subjects with **Subject ID**, optional **name** & **color tag**, **section**, **term**, **notes**, and multiple weekly **day + start–end time picker + classroom number** slots.
- **Responsive timetable**: Weekly proportional grid (`Mon–Fri` / `Mon–Sun` toggle) on Windows & desktop web with side-by-side overlap handling; day selector tabs + agenda cards on Android & mobile web.
- **Homework / tasks & files**: Per-subject tasks with title, description, due date/time, status cycling (`To do` → `In progress` → `Done`), and multi-file uploads (up to **25 MB** per file) to a private `study-files` bucket, plus general subject files.
- **Revocable share links**: Create labeled public read-only web links (`/s/:token`) choosing what to share (timetable, tasks, files) with optional expiry and instant revocation. Friends need no login or app install.

## Project Structure

- `crates/zerius-core/` — Pure Rust domain models, validation, filename sanitization, and timetable overlap/layout engine.
- `crates/zerius-supabase/` — Target-safe async Supabase client (`rustls-tls` on Windows & Android, browser `fetch` on WASM).
- `crates/zerius-app/` — Dioxus 0.7 cross-platform UI (`desktop`, `mobile`, `web` features).
- `supabase/migrations/` — Postgres schema (`0001`), grants/RLS/Storage (`0002`), and read-only share RPC (`0003`).
- `supabase/functions/shared-file-url/` — Edge Function issuing 5-minute signed download URLs (`Content-Disposition: attachment`) for active share tokens.

## 1. Supabase Setup

1. Create a Supabase project (or run locally with Supabase CLI).
2. Apply the SQL migrations in order:
   ```powershell
   supabase link --project-ref <YOUR_PROJECT_REF>
   supabase db push
   ```
   Or execute `0001_init_schema.sql`, `0002_rls_and_storage.sql`, and `0003_share_rpc.sql` in the Supabase SQL Editor.
3. Deploy the file-download Edge Function:
   ```powershell
   supabase functions deploy shared-file-url --no-verify-jwt
   ```
   Optional: set `ALLOWED_ORIGIN` as a function secret to restrict CORS to your Web viewer domain:
   ```powershell
   supabase secrets set ALLOWED_ORIGIN=https://your-web-host.example
   ```
4. Copy your Project URL and Publishable/Anon key from **Project Settings → API** (never put `service_role` in client builds).

## 2. Configure Client Environment

Client configuration is read at **compile time** (so `.env` files do not need to be bundled inside APKs or WASM). See [.env.example](.env.example).

In PowerShell before running `dx`:

```powershell
$env:SUPABASE_URL = "https://YOUR_PROJECT_REF.supabase.co"
$env:SUPABASE_ANON_KEY = "YOUR_PUBLISHABLE_OR_ANON_KEY"
$env:SHARE_BASE_URL = "https://your-web-host.example"
```

## 3. Run & Build

### Run Unit Tests
```powershell
cargo test -p zerius-core
```

### Windows Desktop
```powershell
cd crates/zerius-app
dx serve --desktop
# Release bundle:
dx bundle --desktop --release
```

### Web (Share-Link Viewer)
```powershell
rustup target add wasm32-unknown-unknown
cd crates/zerius-app
dx serve --web
# Production static build:
dx build --web --release
```
When hosting the Web build statically (Cloudflare Pages, Netlify, Vercel), keep the SPA rewrite rule (`_redirects` or `vercel.json`) so direct visits to `/s/<token>` load `index.html`.

### Android
Ensure these environment variables are set (using the installed SDK/NDK paths on this PC):

```powershell
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:LOCALAPPDATA\Android\Sdk\ndk\28.2.13676358"
$env:NDK_HOME = $env:ANDROID_NDK_HOME
$env:Path += ";$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\emulator"
```

Then start an Android emulator or connect a USB-debugging device and run:

```powershell
cd crates/zerius-app
dx serve --android
```

For signed release APKs/AABs, configure `[bundle.android]` with your `jks_file` signing keystore in `crates/zerius-app/Dioxus.toml` (keep `.jks` / `.keystore` files untracked — they are already in `.gitignore`).

## Security Notes

- Every table in `public` has Row-Level Security enabled; `anon` has zero direct table grants.
- Public share links are served solely through `public.get_shared_study_space(p_token)` (omitting `user_id`, email, and `storage_path`).
- Uploaded files live in the private `study-files` bucket; friends download via 5-minute signed URLs with `Content-Disposition: attachment`.
- Note: `SessionStore` currently persists auth tokens in WebView `localStorage` for cross-platform compatibility; for hardened production releases, consider swapping `crates/zerius-app/src/platform.rs` to OS secure storage (Windows Credential Manager / Android EncryptedSharedPreferences).
