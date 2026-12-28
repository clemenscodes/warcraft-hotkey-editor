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
pub fn ScopeTrigger(props: ScopeTriggerView) -> Element {
    let model = ScopeTriggerModel::from(&props);
    let summary = model.summary;
    let open_state = model.open_state;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_haspopup: "true",
            aria_expanded: open_state,
            onclick: click_handler,
            RaceScopeSwatches {}
            ScopeSummary {
                summary,
            }
            ChevronIcon {
                open_state,
            }
        }
    }
}

assert_component!(ScopeTrigger);
