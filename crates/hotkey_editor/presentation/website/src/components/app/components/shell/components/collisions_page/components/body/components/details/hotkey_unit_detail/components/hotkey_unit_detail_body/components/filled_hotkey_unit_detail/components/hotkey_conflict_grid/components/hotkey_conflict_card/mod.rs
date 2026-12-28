mod model;
mod presentation;
mod view;

pub use view::HotkeyConflictCardView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::outline::ConflictCardModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::frame_panel::FramePanel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyConflictCardModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyConflictCard(props: HotkeyConflictCardView) -> Element {
    let model = HotkeyConflictCardModel::from(&props);
    let model = ConflictCardModel::from(&model);
    rsx! {
        div {
            class: CLASS,
            FramePanel {
                model,
            }
        }
    }
}

assert_component!(HotkeyConflictCard);
