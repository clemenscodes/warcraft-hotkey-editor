pub mod components;
mod model;
mod style;
mod view;

pub use view::TierStepperView;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::card_icon_button_host::CardIconButtonHost;
use crate::components::app::components::shell::components::icons::{
    ICON_LEFT_CHEVRON, ICON_CHEVRON_RIGHT,
};
use components::tier_label::TierLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TierStepperModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TierStepper(props: TierStepperView) -> Element {
    let model = TierStepperModel::from(&props);
    let label = model.label;
    let previous_handler = model.previous_handler;
    let next_handler = model.next_handler;
    rsx! {
        div {
            class: CLASS,
            CardIconButtonHost {
                icon: ICON_LEFT_CHEVRON,
                title: "Previous level",
                accessible_label: "Previous level",
                click_handler: previous_handler,
            }
            TierLabel {
                text: label,
            }
            CardIconButtonHost {
                icon: ICON_CHEVRON_RIGHT,
                title: "Next level",
                accessible_label: "Next level",
                click_handler: next_handler,
            }
        }
    }
}

assert_component!(TierStepper);
