# Naming freeze

Binding for the 0.2.0 pre-tag block. Option D: the kit keeps `Theme`, and the UDM adapter is deleted after the tag, not renamed. This file freezes names. It does not tag `v0.2.0` and it does not merge.

## Names

| Topic | Frozen form |
| --- | --- |
| Library key | `@cino-ui` |
| Kit globals | `Theme`, `Lang`, `Icons`, `Motion`, unaliased. Never renamed to `CinoTheme`. |
| App state | `UdmState`, `YeagerState` |
| App strings | `UdmLang`, `YeagerLang` |
| App-local components | `DomainListSheet` (built on kit `ListSheet`), `BrandMark`, `PowerButton` |
| Tokens | Canonical kebab-case (`window-bg`, `group`, `group-alt`, `label`, `label2`) |
| Glyphs | `udm-*` names stay until 0.3.0 |
| Rust crate | `cino_ui`. A path dependency is new for Yeager. UDM may stay `library_paths`-only on the first pass. |
| Rust names | No renames. `parse_hex` stays `[u8; 3]`. `parse_hex_rgba` is not added: no consumer in this block needs an alpha parse. |
| Resources | `vendor/cino-ui/{ui/, src/, Cargo.toml, KIT-VERSION, upstream-files.sha256}` |
| Fonts | `ui/fonts/` |
| Glyphs path | `ui/glyphs/` |
| App assets | `crates/<app>/assets/{tray,brand}` |
| App notes | `vendor/README-<APP>.md` |

`BrandMark` stays in the app. It is not a kit export. The kit `PowerButton` export is unchanged in this block; new app code still treats a product power button as app-local.

## Gates

G1-G5 are merge and CI checks only. Nothing in this kit invokes them from `build.rs` or from application runtime.

## KIT-VERSION

Path: `KIT-VERSION` at the kit root, copied to `vendor/cino-ui/KIT-VERSION`. UTF-8, LF, exactly these five lines, in this order:

```
kit-version: <major.minor.patch>
commit: <40 lowercase hex>
manifest-sha256: <64 lowercase hex>
slint: <major.minor.patch>
edition: <1.18 or 1.19>
```

- `kit-version` is the kit crate version.
- `commit` is the kit commit the pin names. The specimen in this repo names `9450ef545e078be3c9504a0a22f7e11f4536d2b4` (the focus-ring revision this freeze is cut from). A vendor sync rewrites it to the commit that was copied.
- `manifest-sha256` is the SHA-256 of the UTF-8 rendered upstream file manifest (`<digest>  <path>` lines, the bytes `sync_vendor.render_manifest` writes). It is not a hash of `KIT-VERSION` itself.
- `slint` is the Slint version the kit compiles with.
- `edition` is the frozen default for a direct `.slint` compile. `1.18` is that default. `1.19` is opt-in through `CompilerConfiguration::with_edition((1, 19))` and is not the pin.

A pin is parseable when all five lines match that grammar and there is nothing else. `python tools/kit_version.py --selftest` checks the specimen and the rejects.
