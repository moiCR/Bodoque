# Bodoque

Bodoque is an application for managing customers, products, purchases, and invoices, built across multiple languages and technologies for the highest possible performance.

## Stack
- **Desktop App**
  - GPUI (Zed's Framework)
  - Rust (Edition 2024)
  - GPUI Pages (Directory-based routing for GPUI)
- **Mobile App**
  - Kotlin Jetpack Compose
  - Material 3
  - Gradle
- **Backend**
  - TypeScript
  - Bun
  - Hono
  - Prisma 8
  - PostgreSQL
  - Zod
  - pdf-lib & Cloudflare R2 (invoice generation and storage)

## Structure
- **`app/`** — Desktop application built with Rust + GPUI (`gpui-kit`, `gpui-pages`).
- **`android/`** — Mobile application built with Kotlin + Jetpack Compose (`dev.moicr.bodoque`).
- **`backend/`** — REST API built with Bun + Hono + Prisma 8.
- **`utils/`** — Shared theme tokens and UI configuration (`ui.toml`).
- **`public/`** — Shared assets (fonts and SVG icons).

## Features
- **Authentication** — Login and session management with JWT and HMAC signing (`APP_SECRET`).
- **Dashboard** — Business overview summary.
- **Customers** — Customer management along with their purchase and billing history.
- **Products** — Product catalog used in purchases and invoices.
- **Invoices & Periods** — PDF invoice generation, lookup, and storage.

## Requirements
- **Backend**
  - Bun
  - PostgreSQL
  - 1Password CLI (`op`) if using the scripts with `op run --env-file=.env`
- **Desktop App**
  - Rust (toolchain supporting Edition 2024)
- **Mobile App**
  - JDK 11+ and Android SDK (`minSdk 28`, `compileSdk 37`)

## Configuration
Each module includes its own `.env.example` file as a reference:

- **Backend (`backend/.env`)**
  - `DATABASE_URL` and `DIRECT_URL`
  - `APP_SECRET` and `JWT_SECRET`
  - `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, and `R2_BUCKET_NAME`
- **Desktop App (`app/.env`)**
  - `APP_SECRET`
  - `API_BASE_URL` (defaults to `http://localhost:3000`)
- **Mobile App (`android/.env` or environment variables)**
  - `APP_SECRET` (falls back to `app/.env` if not set)
  - `API_BASE_URL` (defaults to `http://10.0.2.2:3000` for the emulator)

## Running
- **Backend**
  ```bash
  cd backend
  bun install
  bun run contract:emit
  bun run db:init
  bun run seed:admin
  bun run dev
  ```
- **Desktop App**
  ```bash
  cd app
  cargo run
  ```
- **Mobile App**
  ```bash
  cd android
  ./gradlew assembleDebug
  ```
  Or open the `android/` directory directly in Android Studio.


