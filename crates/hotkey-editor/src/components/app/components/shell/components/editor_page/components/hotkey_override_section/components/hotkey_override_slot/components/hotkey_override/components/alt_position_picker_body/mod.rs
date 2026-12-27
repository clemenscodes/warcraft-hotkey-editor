pub mod components;
mod model;
mod view;

pub use view::AltPositionPickerBodyView;
mod style;

use components::explanation_text::ExplanationText;
use components::hotkey_alt_position_picker_grid_anchor::HotkeyAltPositionPickerGridAnchor;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::AltPositionPickerBodyModel;

#[component]
pub fn AltPositionPickerBody(props: AltPositionPickerBodyModel) -> Element {
    let AltPositionPickerBodyModel {
        explainer_text,
        grid_config,
    } = props;
    rsx! {
        div {
            class: CLASS,
            ExplanationText {
                text: explainer_text,
            }
            HotkeyAltPositionPickerGridAnchor {
                grid_config,
            }
        }
    }
}

assert_component!(AltPositionPickerBody);
