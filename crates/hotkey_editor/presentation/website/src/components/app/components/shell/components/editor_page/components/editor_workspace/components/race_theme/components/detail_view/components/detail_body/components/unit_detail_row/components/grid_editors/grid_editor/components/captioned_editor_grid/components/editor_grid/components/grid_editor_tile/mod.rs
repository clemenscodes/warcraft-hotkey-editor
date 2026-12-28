mod components;
mod model;
mod presentation;
mod view;

pub use view::GridEditorTileView;
mod style;

use crate::components::app::components::shell::components::tile_face::TileFace;
use components::draggable_marker::DraggableMarker;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GridEditorTileModel;
pub(crate) use presentation::EditorTile;
use presentation::EditorTileChrome;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridEditorTile(props: GridEditorTileView) -> Element {
    let model = GridEditorTileModel::from(&props);
    let coordinate = model.coordinate;
    let icon = model.icon.clone();
    let label = model.label.clone();
    let hotkey = model.hotkey;
    let badge_state = model.badge_state;
    let state = model.state;
    let drag_source_state = model.drag_source_state;
    let drag_hover = model.drag_hover;
    let activity = model.drag_permission;
    let EditorTileChrome {
        tab_index,
        key_press_handler,
        pointer_down_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
        capture_loss_handler,
        click_handler,
        double_click_handler,
    } = EditorTileChrome::from(&model);
    rsx! {
        div {
            class: CLASS,
            tabindex: tab_index,
            onkeydown: key_press_handler,
            onpointerdown: pointer_down_handler,
            onpointermove: pointer_move_handler,
            onpointerup: pointer_up_handler,
            onpointercancel: pointer_cancellation_handler,
            onlostpointercapture: capture_loss_handler,
            onclick: click_handler,
            ondoubleclick: double_click_handler,
            TileFace {
                coordinate,
                icon,
                label,
                hotkey,
                badge_state,
                state,
                drag_source_state,
                drag_hover,
            }
            DraggableMarker {
                activity,
            }
        }
    }
}

assert_component!(GridEditorTile);
