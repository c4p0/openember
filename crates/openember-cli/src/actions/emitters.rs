//! `emitters`: list the emitter blend weights of an `.ember` project and
//! change them from the command line.
//!
//! Each Emitter and Particle Emitter node has a blend weight from 0 to 1.
//! Several emitters that feed the same Simulation mix in proportion to their
//! weights, and a weight of zero turns that emitter off. The command lists
//! every emitter and, when assignments are given, writes the new weights back
//! into the project (`--out` saves a copy instead of editing in place).

use std::path::PathBuf;

use openember_graph::{NodeKind, Project};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::Output;

/// One emitter row of a project, as the command reads and writes it.
struct Row {
    id: u64,
    name: String,
    kind: &'static str,
    weight: f32,
    fuel: f32,
    temperature: f32,
}

/// Runs the `emitters` command.
pub fn emitters(parsed: &Parsed) -> Result<Output, CliError> {
    let project_path = PathBuf::from(
        parsed
            .arg(0)
            .ok_or_else(|| CliError::usage("emitters needs <project>"))?,
    );
    if !project_path.is_file() {
        return Err(CliError::io(
            &project_path,
            std::io::Error::new(std::io::ErrorKind::NotFound, "project file not found"),
        ));
    }
    let mut project = Project::load(&project_path).map_err(|error| {
        CliError::new(
            "project",
            format!("cannot read project {}: {error}", project_path.display()),
        )
    })?;

    // Every assignment is a name or id and a weight in 0..=1.
    let targets = collect_targets(&project)?;
    let assignments: Vec<String> = parsed.args.iter().skip(1).cloned().collect();
    let mut edits: Vec<(usize, f32)> = Vec::new();
    for assignment in &assignments {
        let Some((target, text)) = assignment.split_once('=') else {
            return Err(CliError::usage(format!(
                "assignment {assignment:?} needs the form name=weight"
            )));
        };
        let target = target.trim();
        if target.is_empty() {
            return Err(CliError::usage(format!(
                "assignment {assignment:?} has no emitter name"
            )));
        }
        let weight: f32 = text.trim().parse().map_err(|_| {
            CliError::usage(format!("weight {text:?} for {target} is not a number"))
        })?;
        if !weight.is_finite() || !(0.0..=1.0).contains(&weight) {
            return Err(CliError::usage(format!(
                "weight for {target} must be between 0 and 1, got {text:?}"
            )));
        }
        let index = resolve(&targets, target)?;
        if let Some(existing) = edits.iter_mut().find(|(row, _)| *row == index) {
            existing.1 = weight;
        } else {
            edits.push((index, weight));
        }
    }

    for (index, weight) in &edits {
        let row = &targets[*index];
        set_weight(&mut project, row, *weight)?;
    }

    let rows = collect_rows(&project);
    let mut saved: Option<String> = None;
    if !edits.is_empty() {
        let out = match parsed.flag("--out") {
            Some(path) => PathBuf::from(path),
            None => project_path.clone(),
        };
        project.save(&out).map_err(|error| {
            CliError::new("io", format!("cannot save {}: {error}", out.display()))
        })?;
        saved = Some(out.to_string_lossy().to_string());
    }

    let mut text = String::new();
    for row in &rows {
        text.push_str(&format!(
            "{:>4}  {:<20}  {:<16}  weight {:.2}  fuel {:.2}  temp {:.2}\n",
            row.id, row.name, row.kind, row.weight, row.fuel, row.temperature
        ));
    }
    if let Some(path) = &saved {
        text.push_str(&format!("saved {path}\n"));
    }
    let value = json!({
        "project": project_path.to_string_lossy().to_string(),
        "changed": !edits.is_empty(),
        "saved": saved,
        "emitters": rows.iter().map(|row| json!({
            "id": row.id,
            "name": row.name,
            "type": row.kind,
            "weight": row.weight,
            "fuel": row.fuel,
            "temperature": row.temperature,
        })).collect::<Vec<Value>>(),
    });
    Ok(Output { text, value })
}

/// Lists the emitters of a project, in node id order.
fn collect_rows(project: &Project) -> Vec<Row> {
    project
        .document
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some(Row {
                id: node.id.0,
                name: node.name.clone(),
                kind: "emitter",
                weight: params.weight,
                fuel: params.fuel,
                temperature: params.temperature,
            }),
            NodeKind::ParticleEmitter(params) => Some(Row {
                id: node.id.0,
                name: node.name.clone(),
                kind: "particle_emitter",
                weight: params.weight,
                fuel: params.fuel,
                temperature: params.heat,
            }),
            _ => None,
        })
        .collect()
}

/// Every emitter of a project, keyed by node id, for assignment lookup.
fn collect_targets(project: &Project) -> Result<Vec<Row>, CliError> {
    let targets = collect_rows(project);
    for row in &targets {
        if !row.weight.is_finite() || !(0.0..=1.0).contains(&row.weight) {
            return Err(CliError::new(
                "project",
                format!(
                    "emitter {} has a weight outside 0..=1: {}",
                    row.name, row.weight
                ),
            ));
        }
    }
    Ok(targets)
}

/// Finds the one emitter an assignment names. A node id (`12` or `#12`) or an
/// exact, unique node name resolves; anything else is an error.
fn resolve(targets: &[Row], target: &str) -> Result<usize, CliError> {
    let digits = target.strip_prefix('#').unwrap_or(target);
    if let Ok(id) = digits.parse::<u64>()
        && let Some(index) = targets.iter().position(|row| row.id == id)
    {
        return Ok(index);
    }
    let named: Vec<usize> = targets
        .iter()
        .enumerate()
        .filter(|(_, row)| row.name == target)
        .map(|(index, _)| index)
        .collect();
    match named.as_slice() {
        [one] => Ok(*one),
        [] => Err(CliError::new(
            "emitter",
            format!("no emitter named {target:?}; run emitters <project> to list them"),
        )),
        _ => Err(CliError::new(
            "emitter",
            format!("more than one emitter is named {target:?}; use the node id"),
        )),
    }
}

/// Writes one blend weight into the node of a project.
fn set_weight(project: &mut Project, row: &Row, weight: f32) -> Result<(), CliError> {
    let node = project
        .document
        .graph
        .node_mut(openember_graph::NodeId(row.id))
        .ok_or_else(|| CliError::new("emitter", format!("emitter {} is missing", row.id)))?;
    match &mut node.kind {
        NodeKind::Emitter(params) => params.weight = weight,
        NodeKind::ParticleEmitter(params) => params.weight = weight,
        _ => {
            return Err(CliError::new(
                "emitter",
                format!("{} is not an emitter", row.name),
            ));
        }
    }
    Ok(())
}
