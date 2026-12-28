mod model;
mod view;

pub use view::GhostBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadge;

use model::GhostBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GhostBadge(props: GhostBadgeView) -> Element {
    let model = GhostBadgeModel::from(&props);
    let letter = model.letter;
    let state = model.state;
    rsx! {
        div {
            class: CLASS,
            HotkeyBadge {
                letter,
                state,
            }
        }
    }
}

assert_component!(GhostBadge);
