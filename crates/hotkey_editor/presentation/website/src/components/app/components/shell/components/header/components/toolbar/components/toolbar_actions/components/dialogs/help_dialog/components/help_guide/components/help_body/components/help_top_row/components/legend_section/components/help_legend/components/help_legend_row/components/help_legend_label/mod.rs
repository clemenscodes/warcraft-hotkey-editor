mod model;
mod view;

pub use view::HelpLegendLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpLegendLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpLegendLabel(props: HelpLegendLabelView) -> Element {
    let model = HelpLegendLabelModel::from(&props);
    let label = model.label.clone();
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(HelpLegendLabel);
