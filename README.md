# Laravel Rust on Vercel

Minimal Hello World built with [Laravel Rust](https://laravel.com/rust) (`laravel-rust`) and deployed on Vercel via automatic Rust detection (`Cargo.toml` + `src/main.rs`).

## Route

- `GET /` — `Hello, world!`
- `GET /{name}` — `Hello, {name}!`

## Run locally

Requires Rust 1.99+.

```bash
cargo run
```

## Deploy to Vercel

```bash
vercel deploy
```
