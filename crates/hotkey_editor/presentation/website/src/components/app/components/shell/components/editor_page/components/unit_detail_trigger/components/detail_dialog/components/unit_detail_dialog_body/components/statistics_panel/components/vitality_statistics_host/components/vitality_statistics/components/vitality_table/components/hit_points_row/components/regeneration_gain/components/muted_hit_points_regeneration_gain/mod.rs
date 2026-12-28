mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MutedHitPointsRegenerationGainModel;
use style::CLASS;
use tw_macro::assert_component;
use view::MutedHitPointsRegenerationGainView;

#[component]
pub fn MutedHitPointsRegenerationGain(props: MutedHitPointsRegenerationGainView) -> Element {
    let model = MutedHitPointsRegenerationGainModel::from(&props);
    let text = model.text;
    let mark = model.mark;
    let condition = model.condition;
    rsx! {
        span {
            class: CLASS,
            title: condition,
            {text}
            if let Some(icon) = mark {
                span {
                    aria_hidden: "true",
                    dangerous_inner_html: icon,
                }
            }
        }
    }
}

assert_component!(MutedHitPointsRegenerationGain);
