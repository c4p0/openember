//! `doctor` and `params`.

use openember_core::PARAMETERS;
use serde_json::{Value, json};

use crate::CliError;
use crate::sim;

use super::Output;

/// Reports the build, the backend and the limits.
pub fn doctor() -> Result<Output, CliError> {
    let forced = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    let probe = openember_gpu::headless();
    let (available, device) = match &probe {
        Ok(gpu) => (
            true,
            format!(
                "{} | {:?} | {:?}",
                gpu.adapter_info.name, gpu.adapter_info.backend, gpu.adapter_info.device_type
            ),
        ),
        Err(error) => (false, format!("no GPU adapter: {error}")),
    };
    let backend = if forced || !available { "cpu" } else { "gpu" };
    let note = if forced {
        Some(format!(
            "OPENEMBER_CPU=1 forces the CPU solver at up to {0}^3",
            sim::CPU_FALLBACK_RES
        ))
    } else if available {
        None
    } else {
        Some(format!(
            "CPU solver will be used at up to {0}^3 with no window",
            sim::CPU_FALLBACK_RES
        ))
    };
    let text = format!(
        "openember-cli {}; solver {backend} ({device}); {} presets; voxel limit {}; {} commands{}",
        env!("CARGO_PKG_VERSION"),
        openember_io::PRESET_NAMES.len(),
        openember_core::MAX_VOXELS,
        openember_core::COMMANDS.len(),
        note.as_ref()
            .map(|note| format!("; {note}"))
            .unwrap_or_default()
    );
    Ok(Output {
        text,
        value: json!({
            "build": env!("CARGO_PKG_VERSION"),
            "scene_version": openember_io::SCENE_VERSION,
            "gpu_available": available,
            "solver": backend,
            "device": device,
            "fallback": backend == "cpu",
            "note": note,
            "presets": openember_io::PRESET_NAMES,
            "voxel_limit": openember_core::MAX_VOXELS,
            "cpu_fallback_res": sim::CPU_FALLBACK_RES,
            "commands": openember_core::COMMANDS.len(),
        }),
    })
}

/// Lists every settable field.
pub fn params() -> Result<Output, CliError> {
    let mut text = String::from("fields (name: type = default):\n");
    let list: Vec<Value> = PARAMETERS
        .iter()
        .map(|param| {
            text.push_str(&format!(
                "  {}: {} = {}\n",
                param.name, param.kind, param.default
            ));
            json!({
                "name": param.name,
                "type": param.kind,
                "default": param.default,
                "help": param.help,
            })
        })
        .collect();
    Ok(Output {
        text: text.trim_end().to_owned(),
        value: json!({ "fields": list, "count": list.len() }),
    })
}
