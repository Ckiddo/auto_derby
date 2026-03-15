pub mod camera;
pub mod egui_system;
pub mod my_formatter;
pub mod side_panel_content;
pub mod top_panel_content;

use crate::{
    camera::setup_cameras,
    egui_system::{egui_system, init_my_resource},
    my_formatter::init_tracing,
};
use bevy::{log::LogPlugin, prelude::*};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

// let output = Command::new("adb").arg("devices").output().unwrap();
// let s = String::from_utf8(output.stdout).unwrap();
// println!("{}", s);
const DEVICE_SERIES: &str = "emulator-5554";

fn main() {
    init_tracing();
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.build().disable::<LogPlugin>());
    app.add_plugins(EguiPlugin::default());
    app.add_systems(Startup, (setup_cameras, init_my_resource));
    app.add_systems(EguiPrimaryContextPass, egui_system);
    app.run();
}

#[test]
fn test_capture_image() {
    // use show_image::{ImageInfo, ImageView};
    use crate::my_formatter::MyFormatter;
    use image::ImageReader;
    use std::{
        io::{Cursor, stdout},
        process::Command,
    };

    use tracing::{info, level_filters::LevelFilter};
    use tracing_subscriber::{Layer, layer::SubscriberExt, util::SubscriberInitExt};
    let file_appender = tracing_appender::rolling::hourly("logs", "log");

    // 控制台日志
    let console_layer = tracing_subscriber::fmt::Layer::default()
        .with_writer(stdout)
        .event_format(MyFormatter {})
        .with_ansi(true)
        .with_filter(LevelFilter::INFO);
    // 文件日志
    let file_layer = tracing_subscriber::fmt::Layer::default()
        .with_writer(file_appender)
        .event_format(MyFormatter {})
        .with_ansi(false)
        .with_filter(LevelFilter::INFO);

    tracing_subscriber::registry()
        .with(file_layer)
        .with(console_layer)
        .init();

    let output = Command::new("adb")
        .args(["-s", DEVICE_SERIES, "exec-out", "screencap", "-p"])
        .output()
        .unwrap();

    let img = ImageReader::with_format(Cursor::new(output.stdout), image::ImageFormat::Png)
        .decode()
        .expect("decode fail: ");

    info!("{} {}", img.width(), img.height());

    // let image_view = ImageView::new(ImageInfo::rgba8(img.width(), img.height()), img.as_bytes());
    // let w = show_image::create_window("Image", Default::default()).unwrap();
    // w.set_image("image 001", &image_view).unwrap();
    // w.wait_until_destroyed().unwrap();
}
