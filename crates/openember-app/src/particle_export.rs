//! Writes the particle stream of Burst and Particle Emitter nodes to JSON or
//! CSV files.

use std::path::{Path, PathBuf};

use openember_graph::{
    BurstParams, ExportParticlesParams, Graph, NodeKind, ParticleFileFormat, ParticleStreamType,
};

/// One exported particle row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    frame: u32,
    index: u32,
    spawn_frame: u32,
    at: [f32; 3],
    velocity: [f32; 3],
    size: f32,
    life: f32,
}

fn rows_for_frame(graph: &Graph, params: &ExportParticlesParams, frame: u32) -> Vec<Row> {
    let time = frame as f32 / 60.0;
    let mut out = Vec::new();
    let spawn_low = params.spawn_range[0].min(params.spawn_range[1]);
    let spawn_high = params.spawn_range[0].max(params.spawn_range[1]);
    for node in graph.nodes() {
        match &node.kind {
            NodeKind::Burst(burst) => {
                let spawn_frame = (burst.burst_time * 60.0).round().max(0.0) as u32;
                if spawn_frame < spawn_low || spawn_frame > spawn_high {
                    continue;
                }
                for (index, particle) in openember_graph::burst_particles(burst, time)
                    .into_iter()
                    .enumerate()
                {
                    out.push(Row {
                        frame,
                        index: index as u32,
                        spawn_frame: if params.spawn_per_frame {
                            spawn_frame
                        } else {
                            0
                        },
                        at: particle.at,
                        velocity: particle.velocity,
                        size: particle.radius,
                        life: particle.life,
                    });
                }
            }
            NodeKind::ParticleEmitter(puffs) => {
                // The live stream: one row per puff alive on this frame, with
                // its age and its current radius from the over-life curve.
                for (index, puff) in openember_graph::sample::sprite_puffs(puffs, time)
                    .into_iter()
                    .enumerate()
                {
                    out.push(Row {
                        frame,
                        index: index as u32,
                        spawn_frame: if params.spawn_per_frame { frame } else { 0 },
                        at: puff.at,
                        velocity: puffs.velocity.map(|v| v * puffs.velocity_rate),
                        size: puff.radius,
                        life: puff.life * puffs.life,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

fn json_for(rows: &[Row], stream: ParticleStreamType) -> String {
    let mut out = String::from("[");
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"frame\":{},\"index\":{},\"spawn_frame\":{},\"position\":[{:.6},{:.6},{:.6}],\"size\":{:.6},\"life\":{:.6}",
            row.frame, row.index, row.spawn_frame, row.at[0], row.at[1], row.at[2], row.size, row.life
        ));
        if stream == ParticleStreamType::Full {
            out.push_str(&format!(
                ",\"velocity\":[{:.6},{:.6},{:.6}]",
                row.velocity[0], row.velocity[1], row.velocity[2]
            ));
        }
        out.push('}');
    }
    out.push(']');
    out
}

fn csv_for(rows: &[Row], stream: ParticleStreamType) -> String {
    let mut out = String::from("frame,index,spawn_frame,x,y,z,size,life");
    if stream == ParticleStreamType::Full {
        out.push_str(",vx,vy,vz");
    }
    out.push('\n');
    for row in rows {
        out.push_str(&format!(
            "{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6}",
            row.frame,
            row.index,
            row.spawn_frame,
            row.at[0],
            row.at[1],
            row.at[2],
            row.size,
            row.life
        ));
        if stream == ParticleStreamType::Full {
            out.push_str(&format!(
                ",{:.6},{:.6},{:.6}",
                row.velocity[0], row.velocity[1], row.velocity[2]
            ));
        }
        out.push('\n');
    }
    out
}

/// Writes the particle files of one Export: Particles node. A relative
/// filename lands under `assets/exports`.
pub fn export_node(graph: &Graph, params: &ExportParticlesParams) -> Result<Vec<PathBuf>, String> {
    if !params.active {
        return Err("the Export: Particles node is not active".to_string());
    }
    let base = PathBuf::from(&params.filename);
    let base = if base.is_absolute() {
        base
    } else {
        Path::new("assets/exports").join(base)
    };
    if let Some(parent) = base.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let ext = params.format.name();
    let frames = params.frames();
    let mut written = Vec::new();
    if params.one_file_per_frame {
        for frame in frames {
            let rows = rows_for_frame(graph, params, frame);
            let text = match params.format {
                ParticleFileFormat::Json => json_for(&rows, params.stream_type),
                ParticleFileFormat::Csv => csv_for(&rows, params.stream_type),
            };
            let path = PathBuf::from(format!("{}.{}.{}", base.display(), frame, ext));
            std::fs::write(&path, text).map_err(|error| error.to_string())?;
            written.push(path);
        }
    } else {
        let mut all = Vec::new();
        for frame in frames {
            all.extend(rows_for_frame(graph, params, frame));
        }
        let text = match params.format {
            ParticleFileFormat::Json => json_for(&all, params.stream_type),
            ParticleFileFormat::Csv => csv_for(&all, params.stream_type),
        };
        let path = PathBuf::from(format!("{}.{}", base.display(), ext));
        std::fs::write(&path, text).map_err(|error| error.to_string())?;
        written.push(path);
    }
    Ok(written)
}

/// Export a small run of a burst for tests.
#[allow(dead_code)]
pub fn export_burst(
    graph: &Graph,
    folder: &Path,
    burst: BurstParams,
) -> Result<Vec<PathBuf>, String> {
    let mut graph = graph.clone();
    let _ = graph.add_node(NodeKind::Burst(burst));
    let params = ExportParticlesParams {
        filename: folder.join("burst").to_string_lossy().to_string(),
        format: ParticleFileFormat::Json,
        frame_range: [0, 2],
        frame_step: 1,
        one_file_per_frame: false,
        spawn_per_frame: true,
        ..ExportParticlesParams::default()
    };
    export_node(&graph, &params)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{BurstParams, Graph, NodeKind};

    #[test]
    fn a_small_burst_export_writes_json_that_reads_back() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 12,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let folder = std::env::temp_dir().join(format!("openember-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let files = export_burst(
            &graph,
            &folder,
            BurstParams {
                count: 12,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            },
        );
        let files = files.expect("export runs");
        assert_eq!(files.len(), 1);
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid json");
        let rows = parsed.as_array().expect("array");
        assert!(!rows.is_empty(), "the export writes real particle rows");
        let first = &rows[0];
        assert!(first["position"].is_array());
        assert!(first["velocity"].is_array());
        assert!(first["size"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(first["frame"].is_u64());
        assert!(text.len() > 100);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_particle_emitter_stream_exports_and_follows_its_rate() {
        let mut graph = Graph::default();
        let emitter = graph
            .add_node(NodeKind::ParticleEmitter(
                openember_graph::params::ParticleParams {
                    rate: 40.0,
                    life: 1.0,
                    size: 0.12,
                    count: 40,
                    ..openember_graph::params::ParticleParams::default()
                },
            ))
            .expect("particle emitter");
        let folder =
            std::env::temp_dir().join(format!("openember-export-particles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let params = ExportParticlesParams {
            filename: folder.join("puffs").to_string_lossy().to_string(),
            format: ParticleFileFormat::Json,
            frame_range: [0, 1],
            frame_step: 1,
            one_file_per_frame: false,
            spawn_per_frame: true,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &params).expect("export");
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("json");
        let rows = parsed.as_array().expect("array");
        assert!(!rows.is_empty(), "the particle emitter writes rows");
        assert!(
            rows.iter()
                .any(|row| row["size"].as_f64().unwrap_or(0.0) > 0.0),
            "rows carry the puff size"
        );
        let first_count = rows.len();
        if let Some(node) = graph.node_mut(emitter)
            && let NodeKind::ParticleEmitter(params) = &mut node.kind
        {
            params.rate = 120.0;
        }
        let files = export_node(&graph, &params).expect("export again");
        let text = std::fs::read_to_string(&files[0]).expect("read back");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("json");
        assert!(
            parsed.as_array().expect("array").len() > first_count,
            "the stream follows the emitter rate"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_csv_export_has_a_header_and_rows() {
        let mut graph = Graph::default();
        graph
            .add_node(NodeKind::Burst(BurstParams {
                count: 4,
                duration: 0.0,
                lifespan: 5.0,
                velocity: 0.0,
                ..BurstParams::default()
            }))
            .expect("burst");
        let folder =
            std::env::temp_dir().join(format!("openember-export-csv-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        let params = ExportParticlesParams {
            filename: folder.join("burst.csv").to_string_lossy().to_string(),
            format: ParticleFileFormat::Csv,
            frame_range: [0, 0],
            one_file_per_frame: false,
            ..ExportParticlesParams::default()
        };
        let files = export_node(&graph, &params).expect("export");
        let text = std::fs::read_to_string(&files[0]).expect("read");
        assert!(text.starts_with("frame,index,spawn_frame,x,y,z,size,life"));
        assert!(text.lines().count() > 1);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
