use bevy_egui::egui::{self, panel};

use crate::egui_system::GlobalState;

pub fn top_panel_show(ctx: &egui::Context, res: &mut GlobalState) {
    bevy_egui::egui::TopBottomPanel::new(panel::TopBottomSide::Top, "state").show(ctx, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add(egui::DragValue::new(&mut res.recording.id));

            if let Some(des) = &mut res.recording.describe {
                ui.text_edit_singleline(des);
            } else {
                ui.label("(None)");
            }
        });
    });
}
