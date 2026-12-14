mod excel;

use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::panic::{self, AssertUnwindSafe};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&msg),
            Err(_) => Some(error(Value::Null, -32700, "Parse error")),
        };
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        return Some(error(id, -32600, "Invalid Request"));
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => initialize(&params),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => call_tool(&params),
        _ => return Some(error(id, -32601, &format!("Method not found: {method}"))),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn initialize(params: &Value) -> Value {
    let version = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("2025-06-18");
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "zed-excel-server", "version": env!("CARGO_PKG_VERSION")}
    })
}

fn call_tool(params: &Value) -> Value {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| match name {
        "excel_list_sheets" => excel::list_sheets(&args),
        "excel_preview" => excel::preview(&args),
        "excel_write_cells" => excel::write_cells(&args),
        "excel_export_markdown" => excel::export_markdown(&args),
        other => Err(format!("Unknown tool: {other}")),
    }))
    .unwrap_or_else(|_| Err("internal error while processing the workbook".to_string()));
    let (text, is_error) = match outcome {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

fn tools() -> Value {
    let path = json!({"type": "string", "description": "Path to the .xlsx file. Absolute, or relative to the server working directory."});
    let sheet =
        json!({"type": "string", "description": "Sheet name. Defaults to the first sheet."});
    json!([
        {
            "name": "excel_list_sheets",
            "description": "List the sheets of a workbook with each used range (e.g. A1:D20), or 'empty'.",
            "inputSchema": {
                "type": "object",
                "properties": {"path": path},
                "required": ["path"]
            }
        },
        {
            "name": "excel_preview",
            "description": "Show a sheet range as a Markdown table: column letters across, row numbers down. Formula cells show 'cached value (=FORMULA)', or '=FORMULA' when no cached value exists.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path,
                    "sheet": sheet,
                    "range": {"type": "string", "description": "A1-style range such as A1:F50. Defaults to the used range."},
                    "max_rows": {"type": "integer", "minimum": 1, "default": 100, "description": "Maximum data rows to show. Defaults to 100."}
                },
                "required": ["path"]
            }
        },
        {
            "name": "excel_export_markdown",
            "description": "Write a sheet range as a Markdown table to a file next to the workbook (book.xlsx -> book.xlsx.md), replacing that file. The user opens it in Zed with `markdown: open preview` to see the table in an editor tab. Export again after edits to refresh it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path,
                    "sheet": sheet,
                    "range": {"type": "string", "description": "A1-style range such as A1:F50. Defaults to the used range."},
                    "max_rows": {"type": "integer", "minimum": 1, "default": 10000, "description": "Maximum data rows to write. Defaults to 10000."}
                },
                "required": ["path"]
            }
        },
        {
            "name": "excel_write_cells",
            "description": "Write cell values and save the workbook. Numbers and booleans keep their type. null clears a cell. A string starting with '=' is a formula. Other strings are text. Creates the file or the sheet when missing. Keeps existing content and formatting.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path,
                    "sheet": sheet,
                    "cells": {
                        "type": "object",
                        "description": "Map of A1 references to values, e.g. {\"A1\": \"Total\", \"B1\": \"=SUM(B2:B9)\"}.",
                        "additionalProperties": {"type": ["number", "boolean", "string", "null"]}
                    }
                },
                "required": ["path", "cells"]
            }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_protocol_messages() {
        let init = handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(init["result"]["serverInfo"]["name"], "zed-excel-server");

        let list = handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 4);

        let call = handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "excel_list_sheets", "arguments": {"path": "/nonexistent/x.xlsx"}}})).unwrap();
        assert_eq!(call["id"], 3);
        assert_eq!(call["result"]["isError"], true);

        assert!(
            handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none()
        );
        assert_eq!(
            handle(&json!({"jsonrpc": "2.0", "id": 4, "method": "nope"})).unwrap()["error"]["code"],
            -32601
        );
    }
}
