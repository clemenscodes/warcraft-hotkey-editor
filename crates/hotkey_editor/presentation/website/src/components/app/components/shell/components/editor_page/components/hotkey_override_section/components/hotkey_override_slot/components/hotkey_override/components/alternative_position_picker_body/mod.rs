pub mod components;
mod model;
mod view;

pub use view::AlternativePositionPickerBodyView;
mod style;

use components::explanation_text::ExplanationText;
use components::hotkey_alternative_position_picker_grid_anchor::HotkeyAlternativePositionPickerGridAnchor;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::AlternativePositionPickerBodyModel;

#[component]
pub fn AlternativePositionPickerBody(props: AlternativePositionPickerBodyView) -> Element {
    let model = AlternativePositionPickerBodyModel::from(&props);
    let AlternativePositionPickerBodyModel {
        glossary_text,
        grid_configuration,
    } = model;
    rsx! {
        div {
            class: CLASS,
            ExplanationText {
                text: glossary_text,
            }
            HotkeyAlternativePositionPickerGridAnchor {
                grid_configuration,
            }
        }
    }
}

assert_component!(AlternativePositionPickerBody);
