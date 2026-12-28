mod model;
mod view;

pub use view::MatchupLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MatchupLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MatchupLabel(props: MatchupLabelView) -> Element {
    let model = MatchupLabelModel::from(&props);
    let subject = model.subject;
    rsx! {
        span {
            class: CLASS,
            "{subject}"
        }
    }
}

assert_component!(MatchupLabel);
