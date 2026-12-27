mod model;
mod view;

pub use view::FollowerBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadge;

use model::FollowerBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FollowerBadge(props: FollowerBadgeModel) -> Element {
    let letter = props.letter;
    let state = props.state;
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

assert_component!(FollowerBadge);
