mod model;
mod view;

pub use view::TileBadgeView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TileBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TileBadge(props: TileBadgeView) -> Element {
    let model = TileBadgeModel::from(&props);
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

assert_component!(TileBadge);
