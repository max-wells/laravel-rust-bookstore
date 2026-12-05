# Bookstore

Learning project built with [Laravel for Rust](https://laravel.com/rust/docs): a book catalog with reviews, login, and two roles (regular user, admin). There is no sign up: log in with a seeded account.

## Run

Requires Rust, pnpm and a local PostgreSQL on `127.0.0.1:5432`.

```bash
cp .env.example .env        # then fill POSTGRES_PASSWORD
cargo run -- key:generate   # writes APP_KEY into .env
pnpm install
chmod +x reset_db.sh
./reset_db.sh               # create the database, migrate and seed
pnpm run dev                # http://localhost:8000
```

## Access

Every page needs a login except the home page (`/`) and `/login`. `Authenticate` sits in the `web` middleware group, so a new route is protected unless `src/routes.rs` opts it out. Guests hitting a protected page land on `/login`, then come back to it.

## Accounts

Every seeded account uses the password `password`.

| Email               | Role         | Can                                                                              |
| ------------------- | ------------ | -------------------------------------------------------------------------------- |
| `user@example.com`  | regular user | browse, review books                                                             |
| `admin@example.com` | admin        | + add, edit and delete books, add and edit authors, delete any review, change roles |

## Tests

```bash
cargo test
```
