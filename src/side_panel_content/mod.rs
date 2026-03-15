use bevy_egui::egui;

use crate::egui_system::{GlobalState, RecordingState};

pub fn side_panel_show(ctx: &egui::Context, res: &mut GlobalState) {
    bevy_egui::egui::SidePanel::new(bevy_egui::egui::panel::Side::Left, "states").show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            let mut recording = None;
            for s in res.states.iter() {
                if ui.button(format!("{}: {}", s.id, s.describe)).clicked() {
                    recording = Some(RecordingState {
                        id: s.id,
                        describe: Some(s.describe.clone()),
                        pic: s.pic.clone(),
                        commands: s.commands.clone(),
                        expect_state: s.expcet_state.clone(),
                    });
                }
            }
            if let Some(recording) = recording {
                res.recording = recording;
            }
        });
    });
}
