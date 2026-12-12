//! JSON-RPC routing and the small amount of server state.

use std::path::PathBuf;

use openember_core::SimParams;
use openember_io::{Scene, SceneRender, load_scene};
use serde_json::{Value, json};

use crate::{prompts, resources, tools};

/// The protocol revision this server pins.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// Server name reported in `initialize`.
pub const SERVER_NAME: &str = "openember-mcp";

/// A protocol-level error.
pub struct RpcError {
    /// JSON-RPC error code.
    pub code: i64,
    /// Short message.
    pub message: String,
}

impl RpcError {
    /// A method is not known.
    pub fn method(message: impl Into<String>) -> Self {
        Self {
            code: -32601,
            message: message.into(),
        }
    }

    /// Parameters are missing or wrong.
    pub fn params(message: impl Into<String>) -> Self {
        Self {
            code: -32602,
            message: message.into(),
        }
    }

    /// A resource URI is not known.
    pub fn resource(message: impl Into<String>) -> Self {
        Self {
            code: -32002,
            message: message.into(),
        }
    }
}

/// Live state: the working folder, current scene and last benchmark.
pub struct Server {
    /// Canonical working folder. Every path must stay inside it.
    pub root: PathBuf,
    /// The scene that `openember://scene` returns.
    pub scene: Scene,
    /// The most recent benchmark result, if any.
    pub last_benchmark: Option<Value>,
}

impl Server {
    /// Starts with the plume preset as the current scene.
    pub fn new(root: PathBuf) -> Self {
        let scene = openember_cli::embedded_preset("plume")
            .unwrap_or_else(|| Scene::new("plume", &SimParams::default(), SceneRender::default()));
        Self {
            root,
            scene,
            last_benchmark: None,
        }
    }

    /// Handles one line. `None` means the message was a notification.
    pub fn handle_line(&mut self, line: &str) -> Option<Value> {
        let request: Value = match serde_json::from_str(line) {
            Ok(request) => request,
            Err(error) => {
                return Some(error_response(
                    Value::Null,
                    -32700,
                    &format!("parse error: {error}"),
                ));
            }
        };
        let id = request.get("id").cloned();
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let params = request.get("params").cloned().unwrap_or(Value::Null);
        if method.is_empty() {
            return id.map(|id| error_response(id, -32600, "invalid request: no method"));
        }

        let result = match method.as_str() {
            "initialize" => Ok(self.initialize()),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(tools::list()),
            "tools/call" => tools::call(self, &params),
            "resources/list" => Ok(resources::list()),
            "resources/read" => resources::read(self, &params),
            "prompts/list" => Ok(prompts::list()),
            "prompts/get" => prompts::get(&params),
            other => Err(RpcError::method(format!("method not found: {other}"))),
        };
        let id = id?;
        Some(match result {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(error) => error_response(id, error.code, &error.message),
        })
    }

    fn initialize(&self) -> Value {
        json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {
                "tools": {"listChanged": false},
                "resources": {"subscribe": false, "listChanged": false},
                "prompts": {"listChanged": false},
            },
            "serverInfo": {"name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION")},
            "instructions": "Use these tools to make smoke, tune a scene and export VDB, PNG frames or a still. Start with preset list or preset apply. Every path is relative to this server's working folder.",
        })
    }

    /// Reloads the current scene after a tool changed it.
    pub fn refresh_scene(&mut self, path: &str) {
        if let Ok(scene) = load_scene(&self.root.join(path)) {
            self.scene = scene;
        }
    }
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": message},
    })
}
