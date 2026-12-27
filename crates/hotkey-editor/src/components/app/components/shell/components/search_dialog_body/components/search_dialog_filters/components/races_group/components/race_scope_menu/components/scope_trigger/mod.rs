pub mod components;
mod model;
mod view;

pub use view::ScopeTriggerView;
mod style;

use components::chevron_icon::ChevronIcon;
use components::race_scope_swatches::RaceScopeSwatches;
use components::scope_summary::ScopeSummary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ScopeTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ScopeTrigger(props: ScopeTriggerModel) -> Element {
    let summary = props.summary;
    let is_open = props.is_open;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_haspopup: "true",
            aria_expanded: is_open,
            onclick,
            RaceScopeSwatches {}
            ScopeSummary {
                summary,
            }
            ChevronIcon {
                is_open,
            }
        }
    }
}

assert_component!(ScopeTrigger);
