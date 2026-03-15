
use bevy::prelude::*;
use bevy_egui::{egui::{self, panel}, EguiContexts};
use image::DynamicImage;

// 期望识别出来的状态
struct State {
    // 唯一标识一个State
    id: usize,
    // 状态的简短描述
    describe: String,
    // 符合这些图片识别的，便是该种状态
    pic: Vec<DynamicImage>,
    // 要执行的点击命令
    commands: Vec<(f32, f32)>,

    // 期望下次搜寻的State
    expcet_state: Vec<usize>,
}
impl State {
    fn new(id: usize, describe: &str) -> Self {
        Self {
            id,
            describe: describe.into(),
            pic: vec![],
            commands: vec![],
            expcet_state: vec![],
        }
    }
}

struct RecordingState {
    id: usize,
    describe: Option<String>,
    pic: Vec<DynamicImage>,
    commands: Vec<(f32, f32)>,
    expect_state: Vec<usize>,
}

impl RecordingState {
    fn new() -> Self {
        Self {
            id: 0,
            describe: None,
            pic: vec![],
            commands: vec![],
            expect_state: vec![],
        }
    }
}

#[derive(Resource)]
pub struct GlobalState {
    states: Vec<State>,
    recording: RecordingState,
}

impl GlobalState {
    fn new() -> Self {
        let states = vec![State::new(0, "unknow")];
        Self {
            states,
            recording: RecordingState::new(),
        }
    }
}

pub fn init_my_resource(mut commands: Commands) {
    let res = GlobalState::new();
    commands.insert_resource(res);
}

pub fn egui_system(mut res: ResMut<GlobalState>, mut contexts: EguiContexts) -> Result {
    let ctx = contexts.ctx_mut()?;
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

    bevy_egui::egui::TopBottomPanel::new(panel::TopBottomSide::Top, "state").show(ctx, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add(egui::DragValue::new(&mut res.recording.id));

            if let Some(des) = &mut res.recording.describe {
                ui.text_edit_singleline(des);
            }else{
                ui.label("(None)");
            }
        });
    });
    Ok(())
}
