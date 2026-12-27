mod model;
mod presentation;
mod view;

pub use view::PickerBoardHostView;

use crate::components::app::components::shell::components::key_picker_board::KeyPickerBoard;
use dioxus::prelude::{Element, component, rsx};
use model::PickerBoardHostModel;
use presentation::use_board_keyboard;
use tw_macro::assert_component;

#[component]
pub fn PickerBoardHost(props: PickerBoardHostModel) -> Element {
    use_board_keyboard(&props);
    let columns = props.columns;
    let on_pick = props.on_pick;
    let on_close = props.on_close;
    rsx! {
        KeyPickerBoard {
            columns,
            on_pick,
            on_close,
        }
    }
}

assert_component!(PickerBoardHost);
