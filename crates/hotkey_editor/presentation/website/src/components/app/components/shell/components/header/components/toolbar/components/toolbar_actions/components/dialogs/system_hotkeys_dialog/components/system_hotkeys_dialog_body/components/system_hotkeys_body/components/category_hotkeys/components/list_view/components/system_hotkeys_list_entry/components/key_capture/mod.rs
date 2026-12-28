pub mod components;
mod model;
mod presentation;
mod view;

pub use view::KeyCaptureView;

use components::key_chip::KeyChip;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::picker_dialog::PickerDialog;
use dioxus::prelude::{Element, component, rsx};
use presentation::KeyCapturePresentation;
use presentation::use_key_capture;
use model::KeyCaptureModel;
use tw_macro::assert_component;

#[component]
pub fn KeyCapture(props: KeyCaptureView) -> Element {
    let model = KeyCaptureModel::from(&props);
    let KeyCapturePresentation {
        conflict,
        label,
        click_handler,
        tooltip_text,
        tooltip_position,
        edit_state,
        title,
        current_code,
        conflicts,
        open_state,
        pick_handler,
        close_handler,
    } = use_key_capture(&model);
    rsx! {
        KeyChip {
            conflict,
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        }
        if edit_state {
            PickerDialog {
                title,
                current_code,
                conflicts,
                open_state,
                pick_handler,
                close_handler,
            }
        }
    }
}

assert_component!(KeyCapture);
