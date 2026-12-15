# Bodoque

## Project

- **Bodoque** is a billing, orders, and customer management desktop app built with Rust, GPUI (`gpui-kit` / `gpui-pages`), and a Bun + Hono + Prisma 8 backend.
- Preserve the modern dark/light integrated macOS UI aesthetic defined in `utils/ui.toml` and `LoginPage`.

## Rust

- Write idiomatic Rust (Edition 2024).
- Never use `unwrap()`, `expect()`, or other panicking APIs in production code.
- Propagate errors using `Result` and `?`.
- Avoid unnecessary cloning and allocations; share global managers with `Arc` / `RwLock` or GPUI `Entity`.
- Prefer descriptive names over abbreviations.
- Keep functions focused on a single responsibility.
- Run `cargo fmt` before finishing changes.
- Keep `cargo clippy` free of warnings.
- Do not write comments in Rust source files.

## GPUI & Rendering Rules

- **`render()` Must Be Pure & Side-Effect Free**:
  - Keep rendering declarative. Never run network requests, disk I/O, or state mutations inside `render()`.
  - Never call `window.focus()`, `window.activate_window()`, `window.refresh()`, or `cx.notify()` during `render()`.
  - Focus must only be requested on explicit modal/form openings or user interactions.
  - Never call `router(...).update(|m, cx| m.navigate(...))` inside `cx.listener(...)`; use a plain click closure or defer navigation outside the entity update.
- **Element Reconciliation & Loops**:
  - Any interactive element with `.hover(...)` or `.on_click(...)` created inside a loop must have a unique, stable `.id(...)` (e.g., `("cliente-card", idx)`).
- **Timers & Async Work**:
  - UI timers use `cx.background_executor().timer(duration).await`.
  - Network requests go through `crate::api::ApiClient` on its shared Tokio runtime; never block the UI thread synchronously.
- **State & Caching**:
  - Reuse global `CustomerManager` and `ProductManager` (`app/src/state/`) for in-memory customer list/detail and product catalog caching to avoid redundant backend/DB queries; sync on mutations and clear on logout.
  - Use synchronous `gpui-pages` `Page` with in-memory caching and inline `Skeleton` placeholders (`on_mount` background fetch on cache miss) so route navigation is instantaneous (`0 ms`) without intermediate `AsyncPage` loading screens.
  - Communicate caching, query-count, and state-design trade-offs to the user before implementing new pages or features (wait for confirmation before coding).

## Modularity & Forms

- Keep pages modular with sibling `.rs` files by responsibility (`mod.rs`, `state.rs`, `view.rs`, `modal.rs`, `card.rs`, etc.). Do NOT create subdirectories inside a `gpui-pages` route folder so codegen does not emit unwanted extra routes.
- Forms that reference catalog records (e.g., purchases referencing products) must use a database-backed `Select` picker and block creation when the catalog is empty rather than falling back to freeform manual entry.

## Design System & Components

- Reuse shared components under `app/src/components/`:
  - `card_surface` / `card_surface_hover`: `rounded(px(24.))`, subtle 180° vertical gradient (`muted -> popover`), `border_1()`, `shadow_md()`.
  - `Modal`: spring-animated overlay (`with_spring`), `rounded(px(24.))`, elevated vertical gradient, `shadow_xl()`, `window_corner_radii` backdrop, pill `rounded(px(24.))` action buttons, and bottom clearance above the Dock.
  - `integrated_field`: integrated input container used consistently across forms and modals.
  - `Skeleton`: animated loading placeholders instead of static placeholder boxes.
  - `container_query`: fluid responsive grids where viewport/container width drives column count.
- Colors and theme tokens live exclusively in `utils/ui.toml` and `cx.theme()` / `cx.ui()`.
- Icons are SVGs in `app/assets/icons/`, embedded via `rust-embed` and loaded via `svg().path("icons/...")`.
