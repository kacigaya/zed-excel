# zed-excel

- Root crate `zed-excel`: Zed extension (wasm32-wasip2, `zed_extension_api` 0.7.0). It starts MCP server `excel`.
- `server/`: `zed-excel-server`, a native stdio MCP server (umya-spreadsheet 3.1.1).
- The extension downloads release asset `zed-excel-server-<rust-target>.tar.gz` (`.zip` on Windows) from `kacigaya/zed-excel`. Keep `src/lib.rs` and `.github/workflows/release.yml` in sync.

## Checks (same as CI)

```sh
cargo fmt --all --check
cargo clippy -p zed-excel-server --all-targets -- -D warnings
cargo test -p zed-excel-server
cargo build -p zed-excel --target wasm32-wasip2 --release
cargo clippy -p zed-excel --target wasm32-wasip2 -- -D warnings
```

## Release

Bump `version` in `extension.toml`, `Cargo.toml`, `server/Cargo.toml`, `mcpb/manifest.json` and `server.json`, then push a `v<version>` tag. The release job builds `zed-excel-server.mcpb` from `mcpb/`, fills `version`, `identifier` and `fileSha256` in `server.json`, and publishes it to the MCP registry with `mcp-publisher` (GitHub OIDC).
