# Horizon

A landscape wallpaper generator built with Laravel Rust, Inertia and React.

Shuffle the landscape, choose a colour theme and download a 4K-sized SVG. Each scene URL contains its seed and theme so you can share it or reproduce it.

## Run locally

Use Rust 1.99+ and Node.js 22.18+ with npm. No database or queue worker is required.

```sh
cp .env.example .env
npm ci
npm run build
cargo run --locked -- key:generate
cargo run --locked
```

Open [localhost:8000](http://127.0.0.1:8000). The health endpoint is `/up`.

## Laravel Cloud

Choose the [Laravel Rust runtime](https://laravel.com/rust/docs/deployment#deploying-to-laravel-cloud). Include `npm ci && npm run build` in the build commands. Cloud builds the Rust binary. Leave deploy commands empty. Cloud provides the application key and listening port.

## Checks

```sh
npm run types:check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
