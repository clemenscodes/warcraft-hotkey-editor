mod model;
mod view;

pub use view::RightTooltipView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RightTooltipModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RightTooltip(props: RightTooltipView) -> Element {
    let model = RightTooltipModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(RightTooltip);
