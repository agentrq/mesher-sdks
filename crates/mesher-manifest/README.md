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
| `ai` (AI & Machine Learning) | `ai`, `agent-orchestration`, `video-audio`, `design`, `machine-learning` |
| `software` (Software & data) | `developer-tools`, `cloud-platforms`, `databases`, `security`, `search`, `iot` |
| `data` (Public data & learning) | `government-legal`, `health`, `education`, `news` |
| `travel` (Travel & entertainment) | `travel`, `entertainment` |
| `utilities` (Utilities) | `utilities` |
| `social-media` (Social media) | `social-media` |

Every connector carries its icon: at least one `data:` icon in `icons`,
checked here, so the build fails on a bad one. A host loads a component
without going to the network, so it does not fetch a component's `https:`
icons. A workflow, and a remote server's manifest, which the host builds,
need none; the host fetches and checks a remote server's `https:` icons.
Either way the icon must be:

- **PNG** (`image/png`): 16 to 1024 pixels a side. Every chunk CRC must
  match, the `IDAT` chunks come together last, and nothing may follow
  `IEND`. Only the chunks that draw the picture are allowed (`IHDR`,
  `PLTE`, `IDAT`, `IEND`, `tRNS`, `gAMA`, `cHRM`, `sRGB`, `pHYs`, `bKGD`,
  `sBIT`), each once and at the size its fields take. Text, EXIF, ICC profiles and
  animation are refused: `oxipng --strip all icon.png` removes them.
- **SVG** (`image/svg+xml`): plain UTF-8 XML (no DTD, entities, CDATA, or `>` in a comment) with an
  `<svg xmlns="http://www.w3.org/2000/svg">` root. It may hold only shapes,
  paths, gradients, clip paths, masks, groups, `<use>`, `<symbol>`, text,
  `<title>` and `<desc>`, with presentation attributes. Every `href` and
  `url()` must point to an `#id` inside the icon, and no reference may
  lead back to itself or draw more than 65536 elements in all. `style`
  sets only those presentation properties, and values call only `url`,
  `rgb(a)`, `hsl(a)`, `calc` and the transform functions. Scripts, `on*`
  handlers, `<style>`, `class`, `<foreignObject>`, `<image>`, links and anything
  in another namespace are refused (Inkscape's or Illustrator's extra
  elements and attributes included: export as plain SVG).
- At most 64 KiB, decoded. In a `data:` URI that is not base64, write
  `#` as `%23`.

`mesher_manifest::icon::check_icon(mime_type, bytes)` runs the same
checks on any icon.

A connector that signs in with a key says where the user makes one, and a
service that wants two keys (Datadog's API key and application key) names
the second key's header; the two are one credential, given and replaced
together:

```json
"auth": {
  "required": true,
  "keyUrl": "https://docs.datadoghq.com/account_management/api-app-keys/",
  "schemes": [{ "type": "header", "name": "DD-API-KEY",
                "second": { "name": "DD-APPLICATION-KEY" } }]
}
```

`keyUrl` must be an `https:` URL of at most 2048 printable ASCII
characters, and a `header`, `bearer` or `query` scheme must take the key.
Each header name of a `header` scheme is an RFC 9110 token of at most 128
characters, and not one the host sets (`Host`, `Content-Length`,
`Content-Type`, `Transfer-Encoding`, `Connection`, `Upgrade`, `TE`,
`Trailer`, `Cookie`, `Accept`, `Mcp-Session-Id`, `Mcp-Protocol-Version`,
`Last-Event-ID`). A prefix is at most 32 printable ASCII characters,
does not start with a space and does not end with a letter or digit
(`"Bearer "`, not `"Bearer"`). The second header must differ from the
first, ignoring case.

Some remote MCP servers list their tools for any key and refuse a wrong one
only when a tool is called. Their `remote` block can name a read-only tool
that the host calls, with its arguments, when a key is saved, so a wrong key
is refused there rather than at the first call:

```json
"remote": {
  "url": "https://mcp.example.com/mcp",
  "keyCheck": { "tool": "list_workspaces", "arguments": {} }
}
```

`tool` is the tool's name on the server: 1 to 128 ASCII letters, digits,
`_`, `-` or `.`, as MCP recommends. `arguments` is an object of at most 4096
bytes as JSON, empty when left out. A `header`, `bearer` or `query` scheme
must take the key it checks.

Connector authors do not need this crate directly: `mesher-sdk`'s
`manifest!` runs it at build time.

## Licence

[Apache-2.0](LICENSE).
