mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveHitPointsRegenerationGainModel;
use style::CLASS;
use tw_macro::assert_component;
use view::ActiveHitPointsRegenerationGainView;

#[component]
pub fn ActiveHitPointsRegenerationGain(props: ActiveHitPointsRegenerationGainView) -> Element {
    let model = ActiveHitPointsRegenerationGainModel::from(&props);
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

assert_component!(ActiveHitPointsRegenerationGain);
