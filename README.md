# Laravel Rust on Vercel

Minimal Hello World built with [Laravel Rust](https://laravel.com/rust) (`laravel-rust`) and deployed on Vercel using Vercel's public Rust Functions runtime (`vercel_runtime` + `api/index.rs` + `vercel.json`).

## Route

- `GET /` — `Hello, world!`
- `GET /{name}` — `Hello, {name}!`

## Run locally

Requires Rust 1.99+ and the [Vercel CLI](https://vercel.com/docs/cli).

```bash
vercel dev
```

## Deploy to Vercel

```bash
vercel deploy
```
