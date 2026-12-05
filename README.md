# mesher SDKs

The crates for writing [mesher](https://mesher.sh) connectors, workflows and
hooks in Rust, and the WIT interface a connector implements.

| Path | What it is |
| --- | --- |
| [`crates/mesher-sdk`](crates/mesher-sdk) | Guest SDK: write a connector or workflow as a `wasm32-wasip2` component. |
| [`crates/mesher-sdk-macros`](crates/mesher-sdk-macros) | `manifest!` and `skills!`: check `manifest.json` and skills at build time and embed them in the component. |
| [`crates/mesher-manifest`](crates/mesher-manifest) | The manifest rules. The host runs the same ones, so a manifest that compiles is one the host accepts. |
| [`crates/mesher-hook-sdk`](crates/mesher-hook-sdk) | Write webhook hooks: WASI preview1 commands that run on mesher.sh and AgentRQ alike. |
| [`hooks/generic`](hooks/generic) | The generic hook mesher.sh embeds: any sender that can add a header; checks a shared token and passes the body on. Other hooks (GitHub, Jira, Sentry) live in [agentrq/meshersh-hooks](https://github.com/agentrq/meshersh-hooks). |
| [`wit`](wit) | `mesher:connector`, the world a connector implements, with the WASI 0.2.12 packages it uses. |

## Use

The crates are not on crates.io yet. Depend on this repository:

```toml
[dependencies]
mesher-sdk = { git = "https://github.com/agentrq/mesher-sdks" }
```

## Develop

`scripts/ci.sh` runs every check a change must pass: formatting, the licence
notice, clippy (host, `wasm32-wasip2`, `wasm32-wasip1`), the tests and
`cargo deny check` ([`deny.toml`](deny.toml): RustSec advisories, an
Apache-2.0-compatible licence allowlist, bans, crates.io only);
`scripts/ci.sh fmt clippy` runs only those jobs (`notice fmt clippy test deny`).
GitHub Actions runs the same jobs on every pull request and push to `main`
(`.github/workflows/ci.yml`; `license-review.yml` for `deny`, also weekly).
Dependabot (`.github/dependabot.yml`) bumps every crate and action weekly.
The toolchain is pinned in `rust-toolchain.toml`.

Every source file starts with:

```rust
// Copyright 2026 Contextual, Inc. https://mesher.sh
// This notice may not be modified or removed.
// SPDX-License-Identifier: Apache-2.0
```

## Contributing

Pull requests are closed by default: report bugs and propose changes in an
issue. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[Apache-2.0](LICENSE).
