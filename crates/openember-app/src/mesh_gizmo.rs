//! Thin wireframes of the Shape node's mesh, drawn over the viewport.
//!
//! The volume is drawn by the renderer's own pass, so the wireframe is built as
//! egui lines in the same camera the renderer uses, with the same placement as
//! the emitter (centred on the mesh bounds, then offset and scale). Nothing here
//! changes the volume look.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{ClippedPrimitive, Rect, Shape, Stroke};
use glam::Vec3;
use openember_core::Grid;
use openember_graph::{Graph, NodeKind};
use openember_ui::theme;

use crate::collider_gizmo::{frame_camera, project};

/// Edges drawn at most, so a dense file cannot slow the viewport down.
const MAX_SEGMENTS: usize = 4_000;

/// Triangles of one mesh, or `None` when the file did not load.
type Cached = Option<Vec<[[f32; 3]; 3]>>;

thread_local! {
    /// Triangles read from disk, by path. A mesh is read once.
    static CACHE: RefCell<HashMap<String, Cached>> = RefCell::new(HashMap::new());
}

/// One mesh that should be drawn: its triangles and its placement.
pub(crate) struct Placed {
    pub triangles: Vec<[[f32; 3]; 3]>,
    pub offset: [f32; 3],
    pub scale: f32,
}

/// Every Shape in the graph that has a mesh path that loads.
pub(crate) fn placed(graph: &Graph) -> Vec<Placed> {
    let mut out = Vec::new();
    for node in graph.nodes() {
        // A Shape node's mesh, a Mesh Import node and an Import node all draw.
        let mesh = match &node.kind {
            NodeKind::Shape(shape) => shape.mesh.clone(),
            NodeKind::MeshImport(params) => params.mesh.clone(),
            NodeKind::Import(params) if params.mesh_active() => params.mesh.clone(),
            _ => continue,
        };
        if mesh.path.is_empty() {
            continue;
        }
        let path = mesh.path.clone();
        let triangles = CACHE.with(|cache| {
            cache
                .borrow_mut()
                .entry(path.clone())
                .or_insert_with(|| openember_mesh::load(std::path::Path::new(&path)).ok())
                .clone()
        });
        if let Some(triangles) = triangles {
            out.push(Placed {
                triangles,
                offset: mesh.offset,
                scale: mesh.scale,
            });
        }
    }
    out
}

/// The placed point of a mesh vertex: centred on the bounds, then offset.
fn place(point: [f32; 3], offset: [f32; 3], scale: f32, centre: Vec3) -> Vec3 {
    Vec3::from(offset) + (Vec3::from(point) - centre) * scale
}

fn centre_of(triangles: &[[[f32; 3]; 3]]) -> Vec3 {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for triangle in triangles {
        for point in triangle {
            low = low.min(Vec3::from(*point));
            high = high.max(Vec3::from(*point));
        }
    }
    (low + high) * 0.5
}

/// Tessellated wireframes for the frame's paint jobs.
pub(crate) fn jobs(
    ctx: &egui::Context,
    graph: &Graph,
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let meshes = placed(graph);
    if meshes.is_empty() {
        return Vec::new();
    }
    let (_eye, view) = frame_camera(grid, yaw, pitch, zoom);
    let stroke = Stroke::new(1.0, theme::accent());
    let mut lines = Vec::new();
    let mut drawn = 0;
    for mesh in &meshes {
        let centre = centre_of(&mesh.triangles);
        for triangle in &mesh.triangles {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                if drawn >= MAX_SEGMENTS {
                    break;
                }
                let from = place(triangle[a], mesh.offset, mesh.scale, centre);
                let to = place(triangle[b], mesh.offset, mesh.scale, centre);
                let (Some(from), Some(to)) = (project(from, view, rect), project(to, view, rect))
                else {
                    continue;
                };
                if !rect.contains(from) || !rect.contains(to) {
                    continue;
                }
                lines.push(Shape::line_segment([from, to], stroke));
                drawn += 1;
            }
            if drawn >= MAX_SEGMENTS {
                break;
            }
        }
    }
    if lines.is_empty() {
        return Vec::new();
    }
    let clipped: Vec<egui::epaint::ClippedShape> = lines
        .into_iter()
        .map(|shape| egui::epaint::ClippedShape {
            shape,
            clip_rect: rect,
            transform_after_tessellation: Default::default(),
        })
        .collect();
    ctx.tessellate(clipped, ctx.pixels_per_point())
}
