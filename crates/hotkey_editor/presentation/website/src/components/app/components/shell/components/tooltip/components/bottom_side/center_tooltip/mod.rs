mod model;
mod view;

pub use view::CenterTooltipView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CenterTooltipModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CenterTooltip(props: CenterTooltipView) -> Element {
    let model = CenterTooltipModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(CenterTooltip);
