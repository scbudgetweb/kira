use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::mcp;

const FALLBACK_PROTOCOL_VERSION: &str = "2025-06-18";

pub async fn store(request: Request) -> laravel::Result<Response> {
    // The raw body, not `request.json()`: the input middleware would trim Markdown and turn "" into
    // null, but tools use "" on purpose (parent "" takes an issue out of its epic).
    let content = request.content().map(|bytes| bytes.to_vec()).unwrap_or_default();
    let Ok(message) = serde_json::from_slice::<Value>(&content) else {
        let error = json!({ "code": -32700, "message": "Parse error" });
        return Ok(Json(json!({ "jsonrpc": "2.0", "id": null, "error": error })).into_response());
    };

    // Messages without an id are notifications (e.g. notifications/initialized) and get no reply.
    let Some(id) = message.get("id").cloned() else {
        return Ok(Response::new(StatusCode::ACCEPTED));
    };

    let method = message["method"].as_str().unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let reply = match method {
        "initialize" => json!({ "result": initialize(&params) }),
        "ping" => json!({ "result": {} }),
        "tools/list" => json!({ "result": { "tools": mcp::tools() } }),
        "tools/call" => json!({ "result": call(params).await }),
        _ => json!({ "error": { "code": -32601, "message": format!("Method not found: {method}") } }),
    };

    let mut reply = reply;
    reply["jsonrpc"] = json!("2.0");
    reply["id"] = id;

    Ok(Json(reply).into_response())
}

pub async fn show() -> Response {
    Response::new(StatusCode::METHOD_NOT_ALLOWED)
}

fn initialize(params: &Value) -> Value {
    // Kira only uses the parts of the protocol every version shares, so it agrees to the client's version.
    let version = params["protocolVersion"].as_str().unwrap_or(FALLBACK_PROTOCOL_VERSION);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "kira", "version": env!("CARGO_PKG_VERSION") },
        "instructions": mcp::INSTRUCTIONS,
    })
}

async fn call(params: Value) -> Value {
    let name = params["name"].as_str().unwrap_or_default();
    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    match mcp::call(name, arguments).await {
        Ok(result) => json!({
            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&result).unwrap_or_default() }],
        }),
        Err(error) => json!({
            "content": [{ "type": "text", "text": message(&error) }],
            "isError": true,
        }),
    }
}

fn message(error: &laravel::Error) -> String {
    match error.downcast_ref::<InvalidInput>() {
        Some(invalid) => invalid
            .errors()
            .values()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" "),
        None => error.to_string(),
    }
}
