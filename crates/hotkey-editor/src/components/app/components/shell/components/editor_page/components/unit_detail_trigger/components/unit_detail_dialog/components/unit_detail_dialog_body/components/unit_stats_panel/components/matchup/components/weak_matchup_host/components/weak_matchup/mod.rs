mod model;
mod view;

pub use view::WeakMatchupView;
mod style;

use super::super::super::matchup_label::MatchupLabel;
use super::super::super::matchup_value::MatchupValue;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::WeakMatchupModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WeakMatchup(props: WeakMatchupModel) -> Element {
    let subject = props.subject;
    let multiplier = props.multiplier;
    let title = props.title;
    rsx! {
        div {
            class: CLASS,
            title,
            MatchupLabel {
                subject,
            }
            MatchupValue {
                multiplier,
            }
        }
    }
}

assert_component!(WeakMatchup);
