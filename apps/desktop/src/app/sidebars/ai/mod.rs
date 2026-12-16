use super::super::formatting::{compact_token_unit, usage_amount_label};
use super::*;
use crate::app::ui_helpers::codux_tooltip_container;
use chrono::{Datelike as _, TimeZone as _, Timelike as _};
use codux_runtime::{i18n::translate, settings::locale_from_language_setting};
use gpui_component::progress::Progress;

fn ai_sidebar_text(language: &str, key: &str, fallback: &str) -> String {
    let locale = locale_from_language_setting(language);
    translate(&locale, key, fallback)
}

mod stats;

pub(in crate::app) use stats::ai_stats_sidebar;
