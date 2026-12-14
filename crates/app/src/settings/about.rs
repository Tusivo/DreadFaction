use gpui_kit::component::v_flex;
use gpui_kit::*;

use super::rows::{caption, control_row, text_button};
use crate::{format, updater};

/// DreadFaction is a fork of this project.
const UPSTREAM_URL: &str = "https://github.com/danieldaeschle/rusty-teams";

pub fn render() -> Div {
    let build_id = updater::running_version();
    let copied = build_id.to_owned();
    v_flex()
        .w_full()
        .child(caption("DREADFACTION"))
        .child(control_row(
            "Based on Rusty Teams",
            "DreadFaction is a fork of Rusty Teams by Daniel Däschle, under the MIT licence",
            text_button("settings-upstream", "View on GitHub")
                .on_click(|_, _, cx| app_base::open_link::open_url(cx, UPSTREAM_URL)),
        ))
        .child(control_row(
            "Version",
            format::short_version(build_id, env!("CARGO_PKG_VERSION")),
            div(),
        ))
        .child(control_row(
            "Build",
            build_id.to_owned(),
            text_button("settings-copy-build", "Copy").on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()))
            }),
        ))
}
