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

Every manifest files its connector under one group and one of that group's
categories, by slug, such as `"group": "ai", "category": "machine-learning"`.
The table is `mesher_manifest::taxonomy::GROUPS`; nothing else is accepted:

| Group | Categories |
| --- | --- |
| `productivity` (Work & productivity) | `documents`, `cloud-storage`, `email`, `communication`, `calendar`, `project-management`, `customer-support`, `hr`, `automation` |
| `sales-marketing` (Sales & marketing) | `crm`, `marketing` |
| `finance` (Finance) | `payments`, `finance`, `crypto` |
| `commerce` (Commerce) | `ecommerce`, `local-business`, `real-estate` |
| `ai` (AI & Machine Learning) | `ai`, `video-audio`, `design`, `machine-learning` |
| `software` (Software & data) | `developer-tools`, `cloud-platforms`, `databases`, `security`, `search`, `iot` |
| `data` (Public data & learning) | `government-legal`, `health`, `education`, `news` |
| `travel` (Travel & entertainment) | `travel`, `entertainment` |
| `utilities` (Utilities) | `utilities` |
| `social-media` (Social media) | `social-media` |

Connector authors do not need this crate directly: `mesher-sdk`'s
`manifest!` runs it at build time.

## Licence

[Apache-2.0](LICENSE).
