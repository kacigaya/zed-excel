<p align="center">
  <img src="https://raw.githubusercontent.com/kacigaya/zed-excel/main/assets/zed-excel-logo.svg" alt="Excel for Zed logo" width="200">
</p>

<h1 align="center">Excel for Zed</h1>

<p align="center">
  <strong>Preview and edit Excel <code>.xlsx</code> files from the Zed Agent
  Panel, through a small native MCP server.</strong>
</p>

<p align="center">
  <a href="https://zed.dev/docs/extensions/mcp-extensions"><img alt="Zed MCP server extension" src="https://shieldcn.dev/badge/Zed-extension-084ccf.svg?variant=secondary&amp;logo=zedindustries"></a>
  <a href="https://registry.modelcontextprotocol.io/v0/servers/io.github.kacigaya%2Fzed-excel/versions/latest"><img alt="MCP Registry version" src="https://shieldcn.dev/badge/dynamic/json.svg?url=https%3A%2F%2Fregistry.modelcontextprotocol.io%2Fv0%2Fservers%2Fio.github.kacigaya%252Fzed-excel%2Fversions%2Flatest&amp;query=%24.server.version&amp;label=MCP+Registry&amp;variant=secondary&amp;logo=modelcontextprotocol"></a>
  <a href="https://github.com/kacigaya/zed-excel/blob/main/LICENSE"><img alt="MIT License" src="https://shieldcn.dev/github/license/kacigaya/zed-excel.svg?variant=secondary"></a>
</p>

Zed extensions cannot draw custom editors, so this extension adds an MCP server
named `excel`. The agent uses its tools to show sheets as Markdown tables and
to write cells.

## Tools

| Tool | Arguments | Result |
|---|---|---|
| `excel_list_sheets` | `path` | Each sheet with its used range |
| `excel_preview` | `path`, `sheet?`, `range?` (e.g. `A1:F50`), `max_rows?` (default 100) | Markdown table with column letters and row numbers. Formula cells show `value (=FORMULA)`. |
| `excel_export_markdown` | `path`, `sheet?`, `range?`, `max_rows?` (default 10000) | Writes the table to `book.xlsx.md` next to the workbook. Open it in Zed and run `markdown: open preview` to see it in a tab. |
| `excel_write_cells` | `path`, `sheet?`, `cells` (e.g. `{"A1": "Total", "B1": "=SUM(B2:B9)"}`) | Saves the workbook. Creates the file or sheet if missing. |

Values in `cells`: a number or boolean keeps its type, `null` clears the cell, a string that starts with `=` is a formula, and any other string is text.

Example prompts:

- "Preview /home/me/budget.xlsx"
- "Export /home/me/budget.xlsx to Markdown"
- "In /home/me/budget.xlsx, set B12 to =SUM(B2:B11)"

Use absolute paths. The server does not know the project root.

## Install

The extension is not in Zed's extension list, because Zed no longer accepts new MCP server extensions. Install it as a dev extension:

1. Install Rust with [rustup](https://rustup.rs). Zed uses it to build the extension.
2. Clone this repository:

   ```sh
   git clone https://github.com/kacigaya/zed-excel
   ```

3. In Zed, open the command palette and run `zed: install dev extension`. Select the `zed-excel` folder.
4. On first use, the extension downloads `zed-excel-server` for your platform from the latest [GitHub release](https://github.com/kacigaya/zed-excel/releases).
5. Open the Agent Panel settings and turn on the `excel` server.

If the server does not start, run `zed: open log` and look for `excel`.

### Remote projects

In a remote (SSH) project, Zed runs MCP servers on your local machine by default, so the server cannot see files on the remote host. Zed's remote server cannot start MCP servers from extensions, so install the binary on the remote host and point Zed to it.

1. On the remote host, download the server for its platform (this example is Linux arm64):

   ```sh
   mkdir -p ~/.local/bin
   curl -fsSL https://github.com/kacigaya/zed-excel/releases/latest/download/zed-excel-server-aarch64-unknown-linux-gnu.tar.gz | tar -xz -C ~/.local/bin
   ```

2. In `settings.json`, set `remote` and the absolute path of the binary on the remote host:

   ```json
   {
     "context_servers": {
       "excel": {
         "remote": true,
         "command": "/home/you/.local/bin/zed-excel-server",
         "args": []
       }
     }
   }
   ```

Use paths that exist on the remote host when you ask the agent.

### Custom server build

To use your own build, set the binary path in `settings.json`:

```json
{
  "context_servers": {
    "excel": { "command": "/path/to/zed-excel-server", "args": [] }
  }
}
```

## Other MCP clients

The server is listed in the [MCP registry](https://registry.modelcontextprotocol.io) as `io.github.kacigaya/zed-excel`. Each release also ships `zed-excel-server.mcpb`, a bundle with binaries for Linux, macOS and Windows.

## Limits

- Only `.xlsx`. `.xls`, `.xlsm`, `.ods` and `.csv` are not supported.
- Formulas are not calculated. A formula written by the server shows its value only after Excel or LibreOffice recalculates and saves the file.
- Formatting is kept on save, but charts, images and pivot tables are not tested.
- Zed plans to deprecate MCP server extensions in favor of the MCP registry.

## Development

```sh
cargo test -p zed-excel-server
cargo build -p zed-excel-server --release
cargo build -p zed-excel --target wasm32-wasip2 --release
```

Push a `v*` tag to build release binaries for Linux, macOS and Windows, attach the MCPB bundle, and publish `server.json` to the MCP registry.

## License

MIT
