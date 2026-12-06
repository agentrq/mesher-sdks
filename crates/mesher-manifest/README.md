# mesher-manifest

The rules of a [mesher](https://mesher.sh) connector's `manifest.json`: its
model, every check the host runs on it, and its skills and workflow steps.

The mesher host and [`mesher-sdk`](https://crates.io/crates/mesher-sdk)'s
build-time macros share this crate, so a manifest that compiles is one the
host accepts. JSON Schema checks need the schemas the host vendors, so they
come in through a `SchemaValidator`:

```rust,ignore
let violations = mesher_manifest::validate(&manifest_json, &my_schema_validator);
```

Connector authors do not need this crate directly: `mesher-sdk`'s
`manifest!` runs it at build time.

## Licence

[Apache-2.0](LICENSE).
