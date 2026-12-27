mod model;
mod view;

pub use view::LayoutIntroLineView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LayoutIntroLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutIntroLine(props: LayoutIntroLineModel) -> Element {
    let line = props.line;
    rsx! {
        p {
            class: CLASS,
            {line}
        }
    }
}

assert_component!(LayoutIntroLine);
