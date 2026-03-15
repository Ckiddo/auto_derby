use std::io::stdout;

use tracing::level_filters::LevelFilter;
use tracing_subscriber::{fmt::{FormatEvent, FormatFields}, layer::SubscriberExt, registry::LookupSpan, util::SubscriberInitExt, Layer};

pub struct MyFormatter {}
impl<S, N> FormatEvent<S, N> for MyFormatter
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &tracing_subscriber::fmt::FmtContext<'_, S, N>,
        mut writer: tracing_subscriber::fmt::format::Writer<'_>,
        event: &tracing::Event<'_>,
    ) -> std::fmt::Result {
        let meta = event.metadata();
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        write!(
            writer,
            "[{} {} {}:{}] ",
            ts,
            meta.level(),
            meta.file().unwrap_or("unknown file"),
            meta.line().unwrap_or(0),
        )?;

        // 打印 event 的字段
        ctx.field_format().format_fields(writer.by_ref(), event)?;

        writeln!(writer)
    }
}

pub fn init_tracing(){
    let file_appender = tracing_appender::rolling::hourly("logs", "log");

    // 控制台日志
    let console_layer = tracing_subscriber::fmt::Layer::default()
        .with_writer(stdout)
        .event_format(MyFormatter{})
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

}