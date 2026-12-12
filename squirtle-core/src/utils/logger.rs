// The same logger configuration as the one currently in use in B⋅LAIR

use std::io::Write;
use env_logger::{Builder, Env, fmt::style::{AnsiColor, Color, Style}};

fn indicator_color(level: log::Level, colors: bool) -> Style {
    if !colors { return Style::new(); }
    let color = match level {
        log::Level::Error => Color::Ansi(AnsiColor::Red),
        log::Level::Warn  => Color::Ansi(AnsiColor::Yellow),
        log::Level::Info  => Color::Ansi(AnsiColor::Blue),
        log::Level::Debug => Color::Ansi(AnsiColor::BrightBlack),
        log::Level::Trace => Color::Ansi(AnsiColor::Magenta),
    };
    Style::new().fg_color(Some(color))
}

pub fn init_logging() {
    #[cfg(debug_assertions)]
    unsafe { std::env::set_var("RUST_LOG", "debug"); }
    
    Builder::from_env(Env::default().default_filter_or("warn"))
        .format(|buf, record| {
            let indicator = match record.level() {
                log::Level::Error => "▌e:",
                log::Level::Warn  => "▌w:",
                log::Level::Info  => "▌i:",
                log::Level::Debug => "▌d:",
                log::Level::Trace => "▌t:",
            };

            let is_colors_allowed = buf.default_level_style(record.level()) != Style::new();
            let indicator_color = indicator_color(record.level(), is_colors_allowed);
            let timestamp = buf.timestamp_seconds().to_string().trim_end_matches('Z').replace('T', " ");
            writeln!(
                buf,
                "{indicator_color}{indicator}{indicator_color:#} {timestamp} [{}] {}",
                record.target(),
                record.args()
            )
        })
        .init();
}