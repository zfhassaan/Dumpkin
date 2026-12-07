<p align="center">
  <img src="assets/banner.jpg" alt="DUMPKIN — dump and die for Laravel for Rust" width="920">
</p>

<!-- <p align="center">
  <img src="assets/logo.jpg" alt="DUMPKIN" width="96">
</p> -->

<p align="center">
  <a href="https://crates.io/crates/dump-and-die"><img src="https://img.shields.io/crates/v/dump-and-die.svg?label=crates.io&color=orange" alt="crates.io"></a>
  <a href="https://docs.rs/dump-and-die"><img src="https://img.shields.io/docsrs/dump-and-die?label=docs.rs&color=purple" alt="docs.rs"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-8B5CF6.svg" alt="license"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.99%2B-orange.svg" alt="rust"></a>
  <a href="https://laravel.com/rust"><img src="https://img.shields.io/badge/laravel--rust-0.2-red.svg" alt="laravel-rust"></a>
</p>

# DUMPKIN

by [zfhassaan](https://github.com/zfhassaan)

Dump and die for [Laravel for Rust](https://laravel.com/rust). The crates.io crate is `dump-and-die`. The Rust library is `dumpkin`.

Docs site: [zfhassaan.github.io/dump-and-die](https://zfhassaan.github.io/dump-and-die/#home) · source in `website/` · built output in `docs/`.

`zfhassaan` · `dumpkin` · `laravel` · `laravel-rust` · `dd` · `dump` · `dump-and-die` · `debugging` · `halloween`

Inspect values the way PHP Laravel does: print and continue with `dump`, or print and stop with `dd`. JSON, maps, lists, and calculations render as PHP-style arrays.

## Install

```shell
cargo add dump-and-die
```

Register the provider so a browser request shows the dump page:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(dumpkin::DumpkinServiceProvider);
    })
```

## Usage

```rust
use dumpkin::{dd, dump};

dump(users);
dd(users);

dumpkin::dd!([
    "result" => result,
    "salary" => salary,
    "bonus" => bonus,
    "gross_salary" => salary + bonus,
    "status" => status,
]);

dumpkin::dump!(["net" => gross - expenses]);
```

`dd` stops the current request or command. With `DumpkinServiceProvider` registered, the browser receives a highlighted dump page and the terminal prints the same dump. `dump` prints and continues.

## Crate

| | |
| --- | --- |
| Vendor | [zfhassaan](https://github.com/zfhassaan) |
| Brand | DUMPKIN |
| Crate | `dump-and-die` |
| Library | `dumpkin` |
| Keywords | `dumpkin`, `laravel`, `dump-and-die`, `debugging`, `halloween` |
| Categories | `development-tools::debugging`, `web-programming` |
| License | MIT |
| Rust | 1.99+ |
| laravel-rust | 0.2, default features off |

## Local development

```toml
dump-and-die = { path = "Packages/DUMPKIN" }
```

## License

MIT
