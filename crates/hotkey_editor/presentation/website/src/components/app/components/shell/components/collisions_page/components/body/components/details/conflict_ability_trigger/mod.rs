pub mod components;
mod model;
mod view;

pub use view::ConflictAbilityTriggerView;
mod style;

use components::conflict_ability_icon::ConflictAbilityIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictAbilityTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictAbilityTrigger(props: ConflictAbilityTriggerView) -> Element {
    let model = ConflictAbilityTriggerModel::from(&props);
    let click_handler = model.click_handler;
    let icon_source = model.icon_source;
    let icon_alternative = model.icon_alternative;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            ConflictAbilityIcon {
                source: icon_source,
                alternative: icon_alternative,
            }
        }
    }
}

assert_component!(ConflictAbilityTrigger);
