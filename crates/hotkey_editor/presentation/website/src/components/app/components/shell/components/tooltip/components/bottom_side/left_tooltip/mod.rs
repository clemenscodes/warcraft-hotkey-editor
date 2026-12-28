mod model;
mod view;

pub use view::LeftTooltipView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LeftTooltipModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LeftTooltip(props: LeftTooltipView) -> Element {
    let model = LeftTooltipModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(LeftTooltip);
