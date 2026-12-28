mod model;
mod view;

pub use view::SectionIntroductionView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionIntroductionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionIntroduction(props: SectionIntroductionView) -> Element {
    let model = SectionIntroductionModel::from(&props);
    let text = model.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(SectionIntroduction);
