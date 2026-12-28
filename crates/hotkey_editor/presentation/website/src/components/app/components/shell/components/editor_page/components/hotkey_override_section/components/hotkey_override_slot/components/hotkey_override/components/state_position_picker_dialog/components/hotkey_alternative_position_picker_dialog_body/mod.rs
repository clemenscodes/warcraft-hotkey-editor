mod model;
mod presentation;
mod view;

pub use view::HotkeyAlternativePositionPickerDialogBodyView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::alternative_position_picker_body::AlternativePositionPickerBody;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyAlternativePositionPickerDialogBodyModel;
use presentation::HotkeyAlternativePositionPickerDialogBodyPresentation;
use presentation::use_hotkey_alternative_position_picker_dialog_body;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyAlternativePositionPickerDialogBody(
    props: HotkeyAlternativePositionPickerDialogBodyView,
) -> Element {
    let model = HotkeyAlternativePositionPickerDialogBodyModel::from(&props);
    let HotkeyAlternativePositionPickerDialogBodyPresentation {
        glossary_text,
        grid_configuration,
    } = use_hotkey_alternative_position_picker_dialog_body(&model);
    rsx! {
        div {
            class: CLASS,
            AlternativePositionPickerBody {
                glossary_text,
                grid_configuration,
            }
        }
    }
}

assert_component!(HotkeyAlternativePositionPickerDialogBody);
