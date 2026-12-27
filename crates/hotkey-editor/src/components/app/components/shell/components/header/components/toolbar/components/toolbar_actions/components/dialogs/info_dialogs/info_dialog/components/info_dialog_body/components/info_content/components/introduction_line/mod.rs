mod model;
mod view;

pub use view::IntroductionLineView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IntroductionLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IntroductionLine(props: IntroductionLineModel) -> Element {
    let intro = props.intro;
    rsx! {
        p {
            class: CLASS,
            "{intro}"
        }
    }
}

assert_component!(IntroductionLine);
