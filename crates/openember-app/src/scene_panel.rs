//! The node inspector: the scene nodes and the volume processing nodes.

use egui::{Color32, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::TonePreset;
use openember_graph::{
    AmbientParams, BlendParams, BlurParams, CameraImportParams, CameraLookAtParams,
    CameraNodeParams, DirectionalLightParams, Graph, GroundParams, MeshImportParams, NodeId,
    NodeKind, PointLightParams, RemapParams, ShadeParams, SkyboxParams, SpotLightParams,
    ToneCurveParams, TransformParams, VdbImportParams, VolumeBlend,
};
use openember_ui::theme;

/// Draws the rows for a scene node. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let pinned = target_name(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let mut changed = false;
    match &mut node.kind {
        NodeKind::PointLight(params) => {
            changed |= point_light(ui, id, params, tab);
        }
        NodeKind::SpotLight(params) => {
            changed |= spot_light(ui, id, params, tab);
        }
        NodeKind::CameraLookAt(params) => {
            changed |= camera_look_at(ui, params, tab);
        }
        NodeKind::DirectionalLight(params) => {
            changed |= directional(ui, id, params, tab);
        }
        NodeKind::Ambient(params) => {
            changed |= ambient(ui, id, params, tab);
        }
        NodeKind::Camera(params) => {
            changed |= camera(ui, id, params, tab);
        }
        NodeKind::ToneCurve(params) => {
            changed |= tone(ui, id, params, tab);
        }
        NodeKind::Skybox(params) => {
            changed |= skybox(ui, id, params, tab);
        }
        NodeKind::Ground(params) => {
            changed |= ground(ui, id, params, tab);
        }
        NodeKind::VolumeShade(params) => {
            changed |= shade(ui, id, params, tab);
        }
        NodeKind::Blur(params) => {
            changed |= blur(ui, params, tab);
        }
        NodeKind::Remap(params) => {
            changed |= remap(ui, params, tab);
        }
        NodeKind::Transform(params) => {
            changed |= transform(ui, params, tab);
        }
        NodeKind::Blend(params) => {
            changed |= blend(ui, params, tab);
        }
        NodeKind::MeshImport(params) => {
            changed |= mesh_import(ui, id, params, tab);
        }
        NodeKind::VdbImport(params) => {
            changed |= vdb_import(ui, params, tab);
        }
        NodeKind::CameraImport(params) => {
            changed |= camera_import(ui, params, tab);
        }
        NodeKind::MidiImport(params) => {
            changed |= midi_import(ui, params, tab);
        }
        _ => return false,
    }
    if let Some(name) = pinned {
        ui.label(
            RichText::new(format!("Wired into: {name}"))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    } else {
        ui.label(
            RichText::new("Wire the Scene output into the Render's Scene input.")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    changed
}

fn point_light(ui: &mut Ui, _id: NodeId, params: &mut PointLightParams, _tab: usize) -> bool {
    section(ui, "Point Light", "✦ a lamp inside the volume");
    let mut changed = false;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= row(ui, "Bulb size (m)", &mut params.radius, 0.01, 0.02..=4.0);
    changed |= row(ui, "Falloff", &mut params.falloff, 0.01, 0.2..=8.0);
    changed |= xyz_rows(ui, "Position", &mut params.position, 2.0);
    changed
}

fn spot_light(ui: &mut Ui, id: NodeId, params: &mut SpotLightParams, _tab: usize) -> bool {
    section(ui, "Spot Light", "✦ a cone of light from one point");
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Active")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.checkbox(&mut params.active, "").changed()
        })
        .inner;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= xyz_rows(ui, "Position", &mut params.position, 2.0);
    changed |= xyz_rows(ui, "Target position", &mut params.target, 2.0);
    changed |= row(ui, "Cone angle", &mut params.cone_angle, 0.5, 1.0..=89.0);
    changed |= row(
        ui,
        "Penumbra angle",
        &mut params.penumbra_angle,
        0.5,
        0.0..=60.0,
    );
    changed |= row(ui, "Bulb size", &mut params.bulb_size, 0.01, 0.0..=1.0);
    let direction = params.direction();
    ui.label(
        RichText::new(format!(
            "points [{:.2}, {:.2}, {:.2}]",
            direction[0], direction[1], direction[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    let _ = id;
    changed
}

fn camera_look_at(ui: &mut Ui, params: &mut CameraLookAtParams, _tab: usize) -> bool {
    section(ui, "Camera: Look At", "◎ the point the camera turns to");
    let mut changed = false;
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Active")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.checkbox(&mut params.active, "").changed()
        })
        .inner;
    changed |= xyz_rows(ui, "Focus Position", &mut params.position, 2.0);
    changed |= xyz_rows(ui, "Camera Position", &mut params.camera_position, 2.0);
    changed |= row(ui, "Field of view", &mut params.fov, 0.5, 0.0..=150.0);
    changed |= ui
        .horizontal(|ui| {
            ui.label(
                RichText::new("Coordinate Space")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            let mut value = params.coordinate_space;
            let changed = egui::ComboBox::from_id_salt("camera_look_space")
                .selected_text(match value {
                    0 => "Fixed Position",
                    _ => "Fixed Orientation",
                })
                .show_ui(ui, |ui| {
                    changed_combo(ui, &mut value, 0, "Fixed Position")
                        || changed_combo(ui, &mut value, 1, "Fixed Orientation")
                })
                .inner
                .unwrap_or(false);
            params.coordinate_space = value;
            changed
        })
        .inner;
    changed |= row(
        ui,
        "Camera Radius",
        &mut params.camera_radius,
        0.05,
        0.05..=20.0,
    );
    changed |= row(ui, "Yaw Angle", &mut params.yaw, 1.0, -180.0..=180.0);
    changed |= row(ui, "Pitch Angle", &mut params.pitch, 1.0, -89.0..=89.0);
    ui.label(
        RichText::new("Metres from the box centre. The eye turns without moving.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn directional(ui: &mut Ui, _id: NodeId, params: &mut DirectionalLightParams, _tab: usize) -> bool {
    section(ui, "Directional Light", "✦ a key light from one side");
    let mut changed = false;
    changed |= colour_row_named(ui, "Light color", &mut params.color);
    changed |= row(
        ui,
        "Light intensity",
        &mut params.intensity,
        0.01,
        0.0..=20.0,
    );
    changed |= row(ui, "Azimuth", &mut params.azimuth, 1.0, -180.0..=180.0);
    changed |= row(ui, "Elevation", &mut params.elevation, 1.0, -90.0..=90.0);
    let direction = params.direction();
    ui.label(
        RichText::new(format!(
            "travels [{:.2}, {:.2}, {:.2}]",
            direction[0], direction[1], direction[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    changed
}

fn ambient(ui: &mut Ui, _id: NodeId, params: &mut AmbientParams, _tab: usize) -> bool {
    section(ui, "Ambient", "✦ light from every side");
    let mut changed = false;
    changed |= colour_row_named(ui, "Ambient color", &mut params.color);
    changed |= row(
        ui,
        "Ambient Intensity",
        &mut params.intensity,
        0.01,
        0.0..=4.0,
    );
    changed
}

fn camera(ui: &mut Ui, _id: NodeId, params: &mut CameraNodeParams, tab: usize) -> bool {
    section(ui, "Camera", "◎ the lens the viewport and the export use");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "General", "◇ camera activation");
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Activate")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui.checkbox(&mut params.enabled, "").changed();
            });
        }
        1 => {
            section(ui, "Transform", "◇ camera placement");
            ui.label(
                RichText::new("The viewport camera is placed by the view controls; no separate camera transform rows are wired in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        2 => {
            section(ui, "Display", "◇ lens and sensor");
            let mut fov = params.fov_degrees();
            if row(ui, "Field Of View", &mut fov, 0.5, 2.0..=150.0) {
                let half = (fov.clamp(2.0, 150.0) * 0.5).to_radians();
                params.focal_length = (params.sensor / (2.0 * half.tan())).clamp(8.0, 300.0);
                changed = true;
            }
            changed |= row(ui, "Sensor width (mm)", &mut params.sensor, 0.5, 4.0..=70.0);
        }
        3 => {
            section(ui, "Preview", "◇ depth of field and exposure");
            changed |= row(ui, "Aperture (f)", &mut params.aperture, 0.1, 0.7..=32.0);
            changed |= row(
                ui,
                "Focus (m)",
                &mut params.focus_distance,
                0.05,
                0.1..=50.0,
            );
            changed |= row(ui, "Exposure", &mut params.exposure, 0.01, -8.0..=8.0);
        }
        _ => {
            section(ui, "Backplate", "◇ background plate");
            ui.label(
                RichText::new("No backplate controls are wired in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
    }
    ui.label(
        RichText::new(format!(
            "{:.0}° across the frame, f/{:.1}",
            params.fov_degrees(),
            params.aperture
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    changed
}

fn tone(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams, _tab: usize) -> bool {
    section(
        ui,
        "Tone Curve",
        "◐ the curve every pass and export goes through",
    );
    let mut changed = false;
    changed |= preset_row(ui, id, params);
    changed |= row(ui, "Exposure", &mut params.exposure, 0.01, -8.0..=8.0);
    changed |= row(ui, "Contrast", &mut params.contrast, 0.01, 0.2..=3.0);
    changed |= row(ui, "Gamma", &mut params.gamma, 0.01, 0.6..=4.0);
    changed |= row(ui, "Strength", &mut params.strength, 0.01, 0.0..=1.0);
    changed |= curve_widget(ui, id, params);
    changed
}

fn skybox(ui: &mut Ui, _id: NodeId, params: &mut SkyboxParams, _tab: usize) -> bool {
    section(ui, "Skybox", "☀ a gradient sky behind the volume");
    let mut changed = false;
    changed |= colour_row_named(ui, "Sky", &mut params.top);
    changed |= colour_row_named(ui, "Atmosphere color", &mut params.horizon);
    changed |= colour_row_named(ui, "Background color", &mut params.bottom);
    changed |= row(ui, "Sky intensity", &mut params.strength, 0.01, 0.0..=4.0);
    changed |= row(ui, "Grain", &mut params.noise, 0.01, 0.0..=1.0);
    changed |= row(ui, "Stars", &mut params.stars, 0.01, 0.0..=1.0);
    ui.horizontal(|ui| {
        if ui.button("Dusk").clicked() {
            *params = SkyboxParams::dusk();
            changed = true;
        }
    });
    sky_bar(ui, params);
    changed
}

fn ground(ui: &mut Ui, _id: NodeId, params: &mut GroundParams, _tab: usize) -> bool {
    section(ui, "Ground", "▬ a floor that takes the shadow");
    let mut changed = false;
    changed |= colour_row_named(ui, "Ground primary color", &mut params.color);
    changed |= row(ui, "Height (m)", &mut params.height, 0.01, -4.0..=4.0);
    changed |= row(ui, "Roughness", &mut params.roughness, 0.01, 0.0..=1.0);
    changed |= row(ui, "Soft edge (m)", &mut params.soft_edge, 0.05, 0.0..=8.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Receive shadows")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.checkbox(&mut params.receive_shadows, "").changed();
    });
    changed
}

fn shade(ui: &mut Ui, id: NodeId, params: &mut ShadeParams, tab: usize) -> bool {
    section(ui, "Volume Shade", "◍ the material of the smoke");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Lighting", "◇ shadow density");
            changed |= row(
                ui,
                "Volumetric shadow intensity",
                &mut params.shadow_density,
                0.01,
                0.0..=1.0,
            );
        }
        1 => {
            section(ui, "Scattering", "◇ how much light the smoke scatters");
            changed |= row(
                ui,
                "Scattering intensity",
                &mut params.scatter,
                0.01,
                0.0..=2.0,
            );
        }
        2 => {
            section(ui, "AO (adv)", "◇ ambient occlusion");
            ui.label(
                RichText::new("AO rows live on the scene Shading panel's AO (adv) tab.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        3 => {
            section(ui, "Emissive Masking", "◇ emission gain");
            changed |= row(
                ui,
                "Emissive boost",
                &mut params.emission_scale,
                0.01,
                0.0..=4.0,
            );
        }
        4 => {
            section(ui, "Flames", "◇ flame material");
            ui.label(
                RichText::new("Flame material rows live on the scene Shading panel's Flames tab.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        5 => {
            section(ui, "Smoke", "◇ smoke colour");
            changed |= colour_row(ui, id, &mut params.albedo);
        }
        6 => {
            section(ui, "Fuel", "◇ fuel material");
            ui.label(
                RichText::new("Fuel rows live on the scene Shading panel's Fuel tab.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        _ => {
            section(ui, "Rendering", "◇ march quality");
            let mut steps = params.steps as f32;
            if row(ui, "Steps (0 is auto)", &mut steps, 1.0, 0.0..=512.0) {
                params.steps = steps.round().max(0.0) as u32;
                changed = true;
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Jitter")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui.checkbox(&mut params.jitter, "").changed();
            });
        }
    }
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn blur(ui: &mut Ui, params: &mut BlurParams, _tab: usize) -> bool {
    section(
        ui,
        "Post Process",
        "◌ softens the density and the temperature",
    );
    let mut changed = false;
    changed |= row(ui, "Radius (cells)", &mut params.radius, 0.1, 0.0..=16.0);
    let mut passes = params.passes as f32;
    if row(ui, "Passes", &mut passes, 1.0, 1.0..=3.0) {
        params.passes = passes.round().clamp(1.0, 3.0) as u32;
        changed = true;
    }
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn remap(ui: &mut Ui, params: &mut RemapParams, _tab: usize) -> bool {
    section(ui, "Post Modulation", "◑ cuts the thin end of the density");
    let mut changed = false;
    changed |= row(ui, "Density low", &mut params.low, 0.005, 0.0..=4.0);
    changed |= row(ui, "Density high", &mut params.high, 0.01, 0.01..=8.0);
    changed |= row(ui, "Curve", &mut params.curve, 0.01, 0.05..=6.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Clamp")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.checkbox(&mut params.clamp, "").changed();
    });
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn blend(ui: &mut Ui, params: &mut BlendParams, _tab: usize) -> bool {
    section(ui, "Post Process", "◑ folds a second volume into this one");
    let mut changed = false;
    changed |= ui.checkbox(&mut params.on, "Blend on").changed();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Mode")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for mode in VolumeBlend::ALL {
            if ui
                .selectable_label(params.mode == mode, mode.label())
                .clicked()
            {
                params.mode = mode;
                changed = true;
            }
        }
    });
    changed |= row(ui, "Factor", &mut params.factor, 0.01, 0.0..=1.0);
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn file_row(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let changed = ui
        .horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            ui.add(egui::TextEdit::singleline(value).desired_width(190.0))
                .changed()
        })
        .inner;
    openember_ui::details::chip(ui, label);
    changed
}

fn error_line(ui: &mut Ui, error: &Option<String>) -> bool {
    let Some(text) = error else {
        return false;
    };
    ui.label(
        RichText::new(text)
            .size(theme::FONT_SMALL)
            .color(theme::danger()),
    );
    false
}

fn mesh_import(ui: &mut Ui, id: NodeId, params: &mut MeshImportParams, tab: usize) -> bool {
    section(
        ui,
        "Mesh Import",
        "▽ a file used as a solid or as an emitter",
    );
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Asset", "◇ imported mesh file and use");
            changed |= file_row(ui, "Filepath", &mut params.mesh.path);
            ui.horizontal(|ui| {
                for mode in [
                    openember_graph::MeshMode::Collide,
                    openember_graph::MeshMode::Emit,
                ] {
                    if ui
                        .selectable_label(params.mesh.mode == mode, mode.label())
                        .clicked()
                        && params.mesh.mode != mode
                    {
                        params.mesh.mode = mode;
                        changed = true;
                    }
                }
            });
        }
        2 => {
            section(ui, "Transform", "◇ scale and offset of the mesh");
            changed |= row(ui, "Scale", &mut params.mesh.scale, 0.01, 0.01..=20.0);
            changed |= xyz_rows(ui, "Position offset", &mut params.mesh.offset, 0.02);
        }
        4 => {
            section(ui, "Simulation", "◇ collision sampling");
            let mut samples = params.mesh.samples as f32;
            if row(ui, "Samples", &mut samples, 50.0, 0.0..=200_000.0) {
                params.mesh.samples = samples.max(0.0) as u32;
                changed = true;
            }
        }
        _ => {
            let name = match tab {
                1 => "Animations",
                3 => "Playback",
                5 => "Rendering",
                6 => "Control",
                _ => "Mask",
            };
            section(ui, name, "◇ imported mesh ");
            ui.label(
                RichText::new(format!(
                    "No {name} controls are wired for this mesh in this build."
                ))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
            );
        }
    }
    let extent = params.extent();
    ui.label(
        RichText::new(format!(
            "{} triangles · {:.2} × {:.2} × {:.2} m",
            params.triangles, extent[0], extent[1], extent[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(if params.mesh.mode == openember_graph::MeshMode::Collide {
            "Wired as a solid: smoke parts around it"
        } else {
            "Wired as a surface: density spawns on its faces"
        })
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    let _ = id;
    error_line(ui, &params.error);
    changed
}

fn vdb_import(ui: &mut Ui, params: &mut VdbImportParams, _tab: usize) -> bool {
    section(ui, "Asset", "▦ a volume grid read from a file");
    let mut changed = false;
    changed |= file_row(ui, "Filepath", &mut params.path);
    changed |= row(ui, "Scale", &mut params.scale, 0.01, 0.01..=10.0);
    changed |= row(ui, "Threshold", &mut params.threshold, 0.005, 0.0..=2.0);
    changed |= xyz_rows(ui, "Position offset", &mut params.offset, 0.02);
    ui.label(
        RichText::new(format!(
            "{} · density {:.3} to {:.3}",
            params.summary(),
            params.minimum,
            params.maximum
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    error_line(ui, &params.error);
    changed
}

fn midi_import(ui: &mut Ui, params: &mut openember_graph::MidiImportParams, tab: usize) -> bool {
    use openember_graph::MidiTarget;
    section(ui, "MIDI Import", "♪ note timing read from a .mid file");
    let mut changed = false;
    if tab == 0 {
        changed |= file_row(ui, "File", &mut params.path);
    }
    let tracks = if params.tracks.is_empty() {
        "no track names".to_string()
    } else {
        params.tracks.join(", ")
    };
    ui.label(
        RichText::new(format!(
            "{} bpm · {} notes",
            params.tempo.round(),
            params.notes.len()
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(tracks)
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    ui.separator();
    ui.label(
        RichText::new("Output")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    if tab == 0 {
        return changed;
    }
    let mut remove: Option<usize> = None;
    for (index, route) in params.routes.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            let mut channel = route.channel as f32;
            if ui
                .add(
                    egui::DragValue::new(&mut channel)
                        .speed(0.1)
                        .range(0.0..=15.0),
                )
                .changed()
            {
                route.channel = channel.round().clamp(0.0, 15.0) as u8;
                changed = true;
            }
            let mut target = route.target;
            egui::ComboBox::from_id_salt(("midi_target", index))
                .selected_text(target.label())
                .width(110.0)
                .show_ui(ui, |ui| {
                    for choice in MidiTarget::ALL {
                        if ui
                            .selectable_label(choice == target, choice.label())
                            .clicked()
                        {
                            target = choice;
                        }
                    }
                });
            if target != route.target {
                route.target = target;
                changed = true;
            }
            if ui.small_button("remove").clicked() {
                remove = Some(index);
            }
        });
        ui.horizontal(|ui| {
            if row(ui, "Gain", &mut route.gain, 0.01, -100.0..=100.0) {
                changed = true;
            }
            if row(ui, "Offset", &mut route.offset, 0.01, -100.0..=100.0) {
                changed = true;
            }
        });
    }
    if let Some(index) = remove {
        params.routes.remove(index);
        changed = true;
    }
    if ui.button("Add channel").clicked() {
        params.routes.push(openember_graph::ChannelRoute {
            channel: 0,
            target: MidiTarget::Fuel,
            gain: 1.0,
            offset: 0.0,
        });
        changed = true;
    }
    error_line(ui, &params.error);
    changed
}

fn camera_import(ui: &mut Ui, params: &mut CameraImportParams, tab: usize) -> bool {
    section(ui, "Camera Import", "◉ a shot read from a small JSON file");
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Asset", "◇ camera file");
            changed |= file_row(ui, "Filename", &mut params.path);
            if ui.checkbox(&mut params.enabled, "Activate").changed() {
                changed = true;
            }
        }
        1 => {
            section(
                ui,
                "Transform",
                "◇ camera position and target from the file",
            );
            ui.label(
                RichText::new(format!(
                    "position ({:.2}, {:.2}, {:.2})",
                    params.position[0], params.position[1], params.position[2]
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
            ui.label(
                RichText::new(format!(
                    "target ({:.2}, {:.2}, {:.2})",
                    params.target[0], params.target[1], params.target[2]
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
            ui.label(
                RichText::new("The file sets the camera placement in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        _ => {
            section(ui, "Display", "◇ field of view");
            changed |= row(
                ui,
                "Field of view",
                &mut params.field_of_view,
                0.5,
                1.0..=179.0,
            );
        }
    }
    ui.label(
        RichText::new(format!(
            "position ({:.2}, {:.2}, {:.2})",
            params.position[0], params.position[1], params.position[2]
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    ui.label(
        RichText::new(format!(
            "target ({:.2}, {:.2}, {:.2}) · {:.0}°",
            params.target[0], params.target[1], params.target[2], params.field_of_view
        ))
        .size(theme::FONT_SMALL)
        .color(theme::faint()),
    );
    error_line(ui, &params.error);
    changed
}

fn transform(ui: &mut Ui, params: &mut TransformParams, _tab: usize) -> bool {
    section(ui, "Post Process", "⟳ moves the whole volume in the box");
    let mut changed = false;
    changed |= xyz_rows(ui, "Position", &mut params.position, 0.02);
    changed |= xyz_rows(ui, "Rotation°", &mut params.rotation, 1.0);
    changed |= xyz_rows(ui, "Scale", &mut params.scale, 0.01);
    ui.label(
        RichText::new(params.summary())
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

/// A small strip of the sky gradient, so the three stops read at a glance.
fn sky_bar(ui: &mut Ui, params: &SkyboxParams) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 18.0), Sense::hover());
    let painter = ui.painter_at(rect);
    for slice in 0..32 {
        let t0 = slice as f32 / 32.0;
        let t1 = (slice + 1) as f32 / 32.0;
        let colour = params.sample_row(t0);
        let left = rect.min.x + rect.width() * t0;
        let right = rect.min.x + rect.width() * t1;
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(left, rect.min.y), pos2(right, rect.max.y)),
            0.0,
            Color32::from_rgb(
                (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
            ),
        );
    }
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
}

fn preset_row(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Preset")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("tone_preset", id.to_string()))
            .selected_text(params.preset.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for each in TonePreset::ALL {
                    if ui
                        .selectable_label(params.preset == each, each.label())
                        .clicked()
                    {
                        params.preset = each;
                        params.points = each.points();
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// The curve plot. Each of the four points can be dragged.
fn curve_widget(ui: &mut Ui, id: NodeId, params: &mut ToneCurveParams) -> bool {
    let mut changed = false;
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 120.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let at = |point: [f32; 2]| {
        pos2(
            rect.min.x + 8.0 + point[0] * (rect.width() - 16.0),
            rect.max.y - 8.0 - point[1] * (rect.height() - 16.0),
        )
    };
    // The straight line, for comparison.
    painter.line_segment(
        [at([0.0, 0.0]), at([1.0, 1.0])],
        Stroke::new(1.0, theme::line()),
    );
    let points = params.sorted();
    let line: Vec<_> = (0..=24)
        .map(|step| {
            let x = step as f32 / 24.0;
            at([x, params.sample(x)])
        })
        .collect();
    painter.add(egui::Shape::line(line, Stroke::new(1.4, theme::accent())));
    for (index, point) in points.iter().enumerate() {
        let centre = at(*point);
        let hit = egui::Rect::from_center_size(centre, egui::vec2(14.0, 14.0));
        let response = ui.interact(
            hit,
            ui.scope_id().with(("tone_point", id.0, index)),
            Sense::drag(),
        );
        if response.dragged()
            && let Some(pointer) = ui.ctx().pointer_interact_pos()
        {
            let x = ((pointer.x - rect.min.x - 8.0) / (rect.width() - 16.0)).clamp(0.0, 1.0);
            let y = ((rect.max.y - 8.0 - pointer.y) / (rect.height() - 16.0)).clamp(0.0, 1.0);
            // The two ends only move up and down, so the curve always spans 0..1.
            let next = if index == 0 {
                [0.0, y]
            } else if index == points.len() - 1 {
                [1.0, y]
            } else {
                [x, y]
            };
            params.points[index] = next;
            // The preset no longer describes the curve once a point is moved.
            changed = true;
        }
        painter.circle(
            centre,
            4.5,
            Color32::from_rgb(10, 12, 16),
            Stroke::new(1.6, theme::text()),
        );
    }
    ui.label(
        RichText::new("Drag a point. The ends move up and down only.")
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    changed
}

fn colour_row_named(ui: &mut Ui, name: &str, color: &mut [f32; 3]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(name)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.color_edit_button_rgb(color).changed();
    });
    changed
}

fn colour_row(ui: &mut Ui, id: NodeId, color: &mut [f32; 3]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Colour")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        changed |= ui.color_edit_button_rgb(color).changed();
        let _ = id;
    });
    changed
}

fn changed_combo(ui: &mut Ui, value: &mut u32, code: u32, label: &str) -> bool {
    if ui.selectable_label(*value == code, label).clicked() {
        *value = code;
        return true;
    }
    false
}

fn xyz_rows(ui: &mut Ui, label: &str, value: &mut [f32; 3], speed: f32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    for (axis, name) in ["X", "Y", "Z"].iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{label} {name}"))
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            changed |= ui
                .add(
                    egui::DragValue::new(&mut value[axis])
                        .speed(speed)
                        .range(-4.0..=4.0),
                )
                .changed();
        });
    }
    openember_ui::details::chip(ui, label);
    changed
}

/// Name of the node this scene node feeds, if any.
fn target_name(graph: &Graph, id: NodeId) -> Option<String> {
    graph
        .links()
        .iter()
        .find(|link| link.from.node == id)
        .and_then(|link| graph.node(link.to.node))
        .map(|node| node.name.clone())
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(speed).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}
