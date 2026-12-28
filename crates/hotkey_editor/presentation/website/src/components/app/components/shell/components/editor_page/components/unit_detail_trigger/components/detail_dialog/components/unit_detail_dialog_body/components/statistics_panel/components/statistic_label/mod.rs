mod model;
mod view;

pub use view::StatisticLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatisticLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatisticLabel(props: StatisticLabelView) -> Element {
    let model = StatisticLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(StatisticLabel);
