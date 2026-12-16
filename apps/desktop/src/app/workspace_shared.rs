use super::*;
use codux_runtime::{i18n::translate, settings::locale_from_language_setting};

pub(in crate::app) fn workspace_i18n(language: &str, key: &str, fallback: &str) -> String {
    let locale = locale_from_language_setting(language);
    translate(&locale, key, fallback)
}

pub(in crate::app) fn workspace_header_button(
    id: &'static str,
    cx: &mut Context<CoduxApp>,
) -> Button {
    Button::new(id)
        .compact()
        .h(px(28.0))
        .text_color(cx.theme().foreground)
}
