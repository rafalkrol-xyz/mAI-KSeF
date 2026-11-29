# mAI-KSeF

## Overview

A small Rust CLI for issuing monthly B2B invoices through Poland's
[KSeF 2.0](https://ksef.podatki.gov.pl/aplikacja-podatnika-ksef-20/),
driven by a template you tweak each month. Built as a thin wrapper over the
official [KSeF API](https://github.com/CIRFMF/ksef-api).

Issuing the same recurring invoice through [the Ministry of Finance's portal](https://ap.ksef.mf.gov.pl/)
each month is tedious. This tool renders an invoice from a TOML file into
[FA(3) XML](https://ksef.podatki.gov.pl/informacje-ogolne-ksef-20/struktura-logiczna-fa-3/) and submits it to KSeF
— while keeping your actual rates out of version control.

## Layout

```
ksef-core/   library: invoice model, TOML config, FA(3) XML, KSeF client
ksef-cli/    binary `ksef`: command-line front-end
template.example.toml   committed example (fake rate)
invoice.toml            your real monthly file — GITIGNORED
```

The core/CLI split is deliberate: a future MCP server or web platform becomes a
new front-end over `ksef-core`, not a rewrite.

## Setup

1. Copy the template and edit your real values:
   ```sh
   cp template.example.toml invoice.toml
   # edit invoice.toml — set the real rate, dates, invoice number
   ```
   `invoice.toml` is gitignored, so your rates never land in git.

2. Provide your KSeF token via environment variable (never committed):
   ```sh
   export KSEF_TOKEN="your-token-here"
   ```

## Usage

```sh
ksef build                 # render invoice.toml -> FA(3) XML, print + show totals
ksef build -o out/fa.xml   # write XML to a file instead
ksef auth                  # verify the token authenticates (TEST by default)
ksef issue                 # submit to KSeF TEST
ksef --env prod issue      # submit for real — explicit opt-in
```

### Safety: TEST by default

Every command defaults to the KSeF **TEST** environment. Issuing a real invoice
is hard to reverse, so production is only reached with an explicit `--env prod`.
Validate an invoice end to end on TEST (submit + UPO) before ever using `prod`.

## Status

- [x] Invoice model + TOML config
- [x] FA(3) XML generation for the recurring service-invoice shape
- [x] CLI (`build`, `auth`, `issue`) with TEST-default safety gate
- [x] Unit tests reproducing a known invoice's VAT math
- [ ] **KSeF session/submit/UPO over HTTP** — not yet implemented; next milestone
- [ ] FA(3) XSD validation against the official schema on TEST

> ⚠️ The FA(3) element names follow the published schema for the fields these
> invoices use, but have **not yet been validated against the official XSD on
> the TEST environment**. Do not rely on the output for a real invoice until the
> TEST round-trip passes.

## Development

```sh
cargo build
cargo test
```
