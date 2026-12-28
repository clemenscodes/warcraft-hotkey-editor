pub mod components;
mod model;
mod view;

pub use view::LayoutWorkspaceView;
mod style;

use components::layout_grid::LayoutGrid;
use components::move_hotkey_toggle::MoveHotkeyToggle;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LayoutWorkspaceModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutWorkspace(props: LayoutWorkspaceView) -> Element {
    let model = LayoutWorkspaceModel::from(&props);
    let cells = model.cells;
    let check_state = model.check_state;
    let toggle_handler = model.toggle_handler;
    rsx! {
        div {
            class: CLASS,
            LayoutGrid {
                cells,
            }
            MoveHotkeyToggle {
                check_state,
                toggle_handler,
            }
        }
    }
}

assert_component!(LayoutWorkspace);
