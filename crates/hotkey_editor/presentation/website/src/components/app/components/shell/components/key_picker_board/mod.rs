mod cell;
pub mod components;
mod key_event;
mod model;
mod presentation;
mod view;

pub use view::KeyPickerBoardView;
mod style;

use components::key_picker_column::KeyPickerColumn;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::KeyPickerBoardPresentation;
use style::CLASS;
use tw_macro::assert_component;

pub use cell::{KeyCell, KeyCellState, KeyColumn, KeyWidth};
pub(crate) use key_event::BrowserKeyEvent;
use model::KeyPickerBoardModel;

#[component]
pub fn KeyPickerBoard(props: KeyPickerBoardView) -> Element {
    let model = KeyPickerBoardModel::from(&props);
    let presentation = KeyPickerBoardPresentation::from(&model);
    let columns = presentation.columns;
    let pick_handler = presentation.pick_handler;
    let key_press_handler = presentation.key_press_handler;
    rsx! {
        div {
            class: CLASS,
            role: "group",
            aria_label: "Available hotkeys",
            tabindex: "-1",
            onkeydown: key_press_handler,
            for column in columns {
                {
                    let rows = column.consume_rows();
                    rsx! {
                        KeyPickerColumn {
                            rows,
                            pick_handler,
                        }
                    }
                }
            }
        }
    }
}

assert_component!(KeyPickerBoard);
