pub mod components;
mod model;
mod view;

pub use view::NeutralMatchupHostView;
mod style;

use components::neutral_matchup::NeutralMatchup;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NeutralMatchupHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NeutralMatchupHost(props: NeutralMatchupHostView) -> Element {
    let model = NeutralMatchupHostModel::from(&props);
    let subject = model.subject;
    let multiplier = model.multiplier;
    let title = model.title;
    rsx! {
        div {
            class: CLASS,
            NeutralMatchup {
                subject,
                multiplier,
                title,
            }
        }
    }
}

assert_component!(NeutralMatchupHost);
