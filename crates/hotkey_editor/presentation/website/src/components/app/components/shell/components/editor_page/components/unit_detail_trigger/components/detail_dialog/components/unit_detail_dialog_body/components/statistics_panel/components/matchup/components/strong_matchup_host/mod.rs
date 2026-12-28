pub mod components;
mod model;
mod view;

pub use view::StrongMatchupHostView;
mod style;

use components::strong_matchup::StrongMatchup;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StrongMatchupHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StrongMatchupHost(props: StrongMatchupHostView) -> Element {
    let model = StrongMatchupHostModel::from(&props);
    let subject = model.subject;
    let multiplier = model.multiplier;
    let title = model.title;
    rsx! {
        div {
            class: CLASS,
            StrongMatchup {
                subject,
                multiplier,
                title,
            }
        }
    }
}

assert_component!(StrongMatchupHost);
