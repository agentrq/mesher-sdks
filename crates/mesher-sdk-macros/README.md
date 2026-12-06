# mesher-sdk-macros

The build-time macros of [`mesher-sdk`](https://crates.io/crates/mesher-sdk):

- `manifest!("manifest.json")` checks a connector's manifest against
  [`mesher-manifest`](https://crates.io/crates/mesher-manifest)'s rules and
  embeds it in the component's `mesher:manifest` custom section;
- `skills!("skills")` checks Agent Skills folders and embeds them.

Use them through `mesher-sdk`'s re-exports (`mesher_sdk::manifest!`,
`mesher_sdk::skills!`), not by depending on this crate.

## Licence

[Apache-2.0](LICENSE).
