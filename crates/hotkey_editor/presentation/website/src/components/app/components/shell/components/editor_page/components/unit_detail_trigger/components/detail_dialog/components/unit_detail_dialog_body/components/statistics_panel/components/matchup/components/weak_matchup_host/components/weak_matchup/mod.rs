mod model;
mod view;

pub use view::WeakMatchupView;
mod style;

use super::super::super::matchup_label::MatchupLabel;
use super::super::super::multiplier_value::MultiplierValue;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::WeakMatchupModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WeakMatchup(props: WeakMatchupView) -> Element {
    let model = WeakMatchupModel::from(&props);
    let subject = model.subject;
    let multiplier = model.multiplier;
    let title = model.title;
    rsx! {
        div {
            class: CLASS,
            title,
            MatchupLabel {
                subject,
            }
            MultiplierValue {
                multiplier,
            }
        }
    }
}

assert_component!(WeakMatchup);
