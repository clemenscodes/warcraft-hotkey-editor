mod model;
mod presentation;
mod view;
pub use view::LayoutTileView;
mod state;
mod style;

use crate::components::app::components::shell::components::editable_keycap::EditableKeycap;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LayoutTileModel;
use presentation::LayoutTilePresentation;
pub use state::LayoutTileState;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutTile(props: LayoutTileView) -> Element {
    let model = LayoutTileModel::from(&props);
    let LayoutTilePresentation {
        label,
        keycap_state,
        drag_start_handler,
        drag_end_handler,
        drag_movement_handler,
        drop_handler,
        click_handler,
    } = LayoutTilePresentation::from(&model);
    rsx! {
        button {
            class: CLASS,
            draggable: "true",
            ondragstart: drag_start_handler,
            ondragend: drag_end_handler,
            ondragover: drag_movement_handler,
            ondrop: drop_handler,
            onclick: click_handler,
            EditableKeycap {
                label,
                state: keycap_state,
            }
        }
    }
}

assert_component!(LayoutTile);
