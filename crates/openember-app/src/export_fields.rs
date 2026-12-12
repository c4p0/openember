//! The settings grid of the export inspector.

use egui::Ui;
use openember_io::export::{ExportSettings, Format};
use openember_render::Pass;

pub fn draw(ui: &mut Ui, s: &mut ExportSettings) {
    egui::Grid::new("export_grid")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label("Frames");
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut s.start).range(0..=9999));
                ui.label("to");
                ui.add(egui::DragValue::new(&mut s.end).range(0..=9999));
                ui.label("step");
                ui.add(egui::DragValue::new(&mut s.step).range(1..=120));
            });
            ui.end_row();
            ui.label("Size");
            ui.horizontal(|ui| {
                for width in [512, 1024, 1920] {
                    ui.selectable_value(&mut s.width, width, width.to_string());
                }
                ui.label("x");
                for height in [720, 1080, 2160] {
                    ui.selectable_value(&mut s.height, height, height.to_string());
                }
            });
            ui.end_row();
            ui.label("Pass");
            egui::ComboBox::from_id_salt("export_pass")
                .selected_text(s.pass.clone())
                .show_ui(ui, |ui| {
                    for pass in Pass::ALL {
                        let item =
                            ui.selectable_value(&mut s.pass, pass.name().to_string(), pass.label());
                        if pass == Pass::Pressure {
                            item.on_hover_text("pressure field of the projection solve");
                        }
                    }
                });
            ui.end_row();
            ui.label("Quality");
            ui.horizontal(|ui| {
                for quality in ["low", "high"] {
                    ui.selectable_value(&mut s.quality, quality.to_string(), quality);
                }
            });
            ui.end_row();
            ui.label("Frames / second");
            ui.add(egui::DragValue::new(&mut s.fps).range(1..=240));
            ui.end_row();
            ui.label("Format");
            egui::ComboBox::from_id_salt("export_format")
                .selected_text(s.format.label())
                .show_ui(ui, |ui| {
                    for format in Format::ALL {
                        ui.selectable_value(&mut s.format, format, format.label());
                    }
                });
            ui.end_row();
            if s.format == Format::Gif {
                ui.label("");
                ui.label("Loops forever, 256 colours, no dithering");
                ui.end_row();
            }
            if s.format == Format::Mp4 {
                ui.label("");
                ui.label("MP4 needs ffmpeg on the PATH");
                ui.end_row();
            }
            ui.label("Pattern");
            ui.add(egui::TextEdit::singleline(&mut s.pattern).desired_width(210.0));
            ui.end_row();
            ui.label("Folder");
            ui.horizontal(|ui| {
                let mut folder = s.folder.display().to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut folder).desired_width(168.0))
                    .changed()
                {
                    s.folder = folder.into();
                }
                ui.label(&s.name);
            });
            ui.end_row();
            if s.format == Format::Flipbook {
                ui.label("Flipbook");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut s.columns).range(1..=32));
                    ui.label("columns");
                    ui.add(egui::DragValue::new(&mut s.rows).range(1..=32));
                    ui.label("rows");
                });
                ui.end_row();
            }
        });
}
