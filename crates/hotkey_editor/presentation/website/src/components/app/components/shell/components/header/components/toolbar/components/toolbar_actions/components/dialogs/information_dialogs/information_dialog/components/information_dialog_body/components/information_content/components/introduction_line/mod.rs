mod model;
mod view;

pub use view::IntroductionLineView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IntroductionLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IntroductionLine(props: IntroductionLineView) -> Element {
    let model = IntroductionLineModel::from(&props);
    let introduction = model.introduction;
    rsx! {
        p {
            class: CLASS,
            "{introduction}"
        }
    }
}

assert_component!(IntroductionLine);
