pub mod components;
mod model;
mod view;

pub use view::EditorGridView;
mod style;

use components::grid_editor_tile::{EditorTile, GridEditorTile};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EditorGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EditorGrid(props: EditorGridView) -> Element {
    let model = EditorGridModel::from(&props);
    let tiles = model.tiles;
    rsx! {
        div {
            class: CLASS,
            for EditorTile {
        coordinate,
        icon,
        label,
        hotkey,
        badge_state,
        state,
        drag_source_state,
        drag_hover,
        focus_permission,
        drag_permission,
        key_press_handler,
        pointer_down_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
        capture_loss_handler,
        click_handler,
        double_click_handler,
    } in tiles {
                GridEditorTile {
                    coordinate,
                    icon,
                    label,
                    hotkey,
                    badge_state,
                    state,
                    drag_source_state,
                    drag_hover,
                    focus_permission,
                    drag_permission,
                    key_press_handler,
                    pointer_down_handler,
                    pointer_move_handler,
                    pointer_up_handler,
                    pointer_cancellation_handler,
                    capture_loss_handler,
                    click_handler,
                    double_click_handler,
                }
            }
        }
    }
}

assert_component!(EditorGrid);
