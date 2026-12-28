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
pub fn PickerBoardHost(props: PickerBoardHostView) -> Element {
    let model = PickerBoardHostModel::from(&props);
    use_board_keyboard(&model);
    let columns = model.columns;
    let pick_handler = model.pick_handler;
    rsx! {
        KeyPickerBoard {
            columns,
            pick_handler,
        }
    }
}

assert_component!(PickerBoardHost);
