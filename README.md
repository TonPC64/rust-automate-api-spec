# Rust Automate API Spec

Rust equivalent of [go-automate-api-spec](https://github.com/TonPC64/go-automate-api-spec) using [`utoipa`](https://github.com/juhaku/utoipa), **Docusaurus**, **Redocusaurus**, **pre-commit**, and **GitHub Actions**.

## Frameworks Included

- `crates/axum-api` — Axum + `utoipa-axum` (port `8081`)
- `crates/actix-api` — Actix Web + `utoipa` (port `8082`)
- `crates/rocket-api` — Rocket + `utoipa` (port `8083`)
- `crates/spec-gen` — Exports OpenAPI 3.1 YAML specs into `apispec/<framework>/openapi.yaml`

## Setup and Usage

```bash
# Install pre-commit
make prepare

# Fetch Rust & Node dependencies
make install

# Install pre-commit git hook (auto-regenerates OpenAPI specs on commit)
make re-hooks

# Generate OpenAPI YAML files
make generate.api-spec

# Generate specs and start local Docusaurus dev server
make dev.document
```
