# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs`: application configuration (`Application::configure()`), migrations, auth, routing, and middleware (`Authenticate` is in the `web` group: protected by default).
- `src/routes.rs`: the `web` routes, built from each slice; public routes opt out of `Authenticate` here.
- `src/http.rs`: `HandleInertiaRequests`, its typed shared props (`auth.user`, `auth.can`), and `toast(...)` for flash messages.
- `src/features/<slice>/`: vertical slices (`auth`, `home`, `books`, `authors`, `reviews`, `users`). Each holds what it needs among its model, `dto.rs`, `handlers.rs`, `policy.rs` and `routes.rs`; `mod.rs` only lists `pub mod` lines.
- `src/features/users/role.rs`: `Role` (`RegularUser`, `Admin`), with strum `Display` (labels) and `VariantArray` (the list). What a role may do lives in the policy of the slice it touches; code asks `user.is_admin()`, never compares `Role` directly.
- `database/migrations/`: migrations. `database/seeders.rs`: demo catalog and accounts.
- `public/covers/`: seeded cover images, served statically.
- `resources/js/pages/`: Inertia React pages (kebab-case files, `type` over `interface`).
- `tests/`: feature tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `pnpm run types:check`
- Lint/format frontend: `pnpm run check` / `pnpm run check:fix`
- Build frontend assets: `pnpm run build` (or `pnpm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks: use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders: organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource. Register them with `resource!` (import the slice's `handlers` under the resource name, e.g. `handlers as books`).
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly, only for a non-obvious *why*, never to narrate what the code does.
- Authorize a write in its form type (`#[validate(authorize(..))]`) when one form maps to one ability (`StoreAuthor` / `UpdateAuthor`); when create and edit share a form (`BookForm`), call `user.authorize(..)` first thing in the handler. Hiding a button is never the check.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps`: Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models`: Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input`: Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization`: Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows`: Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps`: Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend`: Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust`: Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
