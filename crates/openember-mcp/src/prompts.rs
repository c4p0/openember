//! Two ready prompts with real steps.

use serde_json::{Value, json};

use crate::server::RpcError;

const PLUME: &str = "make a plume";
const EXPLOSION: &str = "make an explosion in a box";

/// `prompts/list`.
pub fn list() -> Value {
    json!({
        "prompts": [
            {
                "name": PLUME,
                "description": "Create a rising smoke plume, tune it and export a VDB and a still.",
                "arguments": arguments(),
            },
            {
                "name": EXPLOSION,
                "description": "Create an explosion in a box, tune it and export a VDB and a still.",
                "arguments": arguments(),
            },
        ],
    })
}

fn arguments() -> Value {
    json!([
        {
            "name": "frames",
            "description": "How many frames to simulate and write. Default 120.",
            "required": false,
        },
        {
            "name": "resolution",
            "description": "Cubic simulation resolution. Default 32; above 128 needs allow-large.",
            "required": false,
        },
    ])
}

/// `prompts/get`.
pub fn get(params: &Value) -> Result<Value, RpcError> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| RpcError::params("prompts/get needs a name"))?;
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    let frames = argument(&arguments, "frames", "120");
    let resolution = argument(&arguments, "resolution", "32");
    let (preset, subject) = match name {
        PLUME => ("plume", "a rising smoke plume"),
        EXPLOSION => ("explosion", "an explosion in a box"),
        other => return Err(RpcError::params(format!("unknown prompt: {other}"))),
    };
    let text = format!(
        "Make {subject} with OpenEmber, using the MCP tools in this server.\n\
         1. Call preset apply with name \"{preset}\" and out \"{preset}.json\".\n\
         2. Call run with scene \"{preset}.json\", frames {frames}, out \"frames\", res {resolution}.\n\
         3. Read openember://params if you need field names.\n\
         4. To change the look, call set with two key=value assignments, for example buoyancy=2.4 and vorticity=0.8.\n\
         5. Call export vdb with scene \"{preset}.json\", out \"{preset}.vdb\", frames {frames}, res {resolution}.\n\
         6. Call render still with scene \"{preset}.json\", frame 60, out \"still.png\", size \"1280x720\", res {resolution}.\n\
         Every tool returns JSON with version, ok and file sizes. If ok is false, read error.code and error.message before you change the call."
    );
    Ok(json!({
        "description": format!("Make {subject} and export it."),
        "messages": [{"role": "user", "content": {"type": "text", "text": text}}],
    }))
}

fn argument(arguments: &Value, name: &str, default: &str) -> String {
    arguments
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}
