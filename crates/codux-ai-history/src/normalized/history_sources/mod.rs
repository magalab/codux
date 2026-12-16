use super::*;

mod agy;
mod claude;
mod codex;
mod opencode;

pub fn history_source_drivers() -> &'static [HistorySourceDriver] {
    &[
        claude::DRIVER,
        codex::DRIVER,
        agy::DRIVER,
        opencode::DRIVER,
    ]
}

pub fn history_source_progress(source: &str) -> f64 {
    match source {
        "claude" => 0.38,
        "codex" => 0.58,
        "agy" => 0.78,
        "opencode" => 0.89,
        _ => 0.88,
    }
}
