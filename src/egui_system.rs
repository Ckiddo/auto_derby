use bevy::prelude::*;
use bevy_egui::EguiContexts;
use image::DynamicImage;

use crate::{side_panel_content::side_panel_show, top_panel_content::top_panel_show};

// 期望识别出来的状态
pub struct State {
    // 唯一标识一个State
    pub id: usize,
    // 状态的简短描述
    pub describe: String,
    // 符合这些图片识别的，便是该种状态
    pub pic: Vec<DynamicImage>,
    // 要执行的点击命令
    pub commands: Vec<(f32, f32)>,

    // 期望下次搜寻的State
    pub expcet_state: Vec<usize>,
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

pub struct RecordingState {
    pub id: usize,
    pub describe: Option<String>,
    pub pic: Vec<DynamicImage>,
    pub commands: Vec<(f32, f32)>,
    pub expect_state: Vec<usize>,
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
    pub states: Vec<State>,
    pub recording: RecordingState,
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
    side_panel_show(ctx, res.as_mut());

    top_panel_show(ctx, res.as_mut());

    Ok(())
}
