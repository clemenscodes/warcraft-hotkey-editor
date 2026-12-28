mod model;
mod presentation;
mod view;

pub use view::HotkeyUpgradePositionPickerBodyView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::alternative_position_picker_body::AlternativePositionPickerBody;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyUpgradePositionPickerBodyModel;
use presentation::HotkeyUpgradePositionPickerBodyPresentation;
use presentation::use_hotkey_upgrade_position_picker_body;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyUpgradePositionPickerBody(props: HotkeyUpgradePositionPickerBodyView) -> Element {
    let model = HotkeyUpgradePositionPickerBodyModel::from(&props);
    let HotkeyUpgradePositionPickerBodyPresentation {
        glossary_text,
        grid_configuration,
    } = use_hotkey_upgrade_position_picker_body(&model);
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

assert_component!(HotkeyUpgradePositionPickerBody);
