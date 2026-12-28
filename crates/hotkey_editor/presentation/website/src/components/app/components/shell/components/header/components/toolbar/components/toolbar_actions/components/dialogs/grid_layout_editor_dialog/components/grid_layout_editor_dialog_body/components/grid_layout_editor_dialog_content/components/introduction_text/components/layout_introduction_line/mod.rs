mod model;
mod view;

pub use view::LayoutIntroductionLineView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LayoutIntroductionLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutIntroductionLine(props: LayoutIntroductionLineView) -> Element {
    let model = LayoutIntroductionLineModel::from(&props);
    let line = model.line;
    rsx! {
        p {
            class: CLASS,
            {line}
        }
    }
}

assert_component!(LayoutIntroductionLine);
