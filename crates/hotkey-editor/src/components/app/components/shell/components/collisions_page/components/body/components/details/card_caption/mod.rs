mod model;
mod view;

pub use view::CardCaptionView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardCaptionModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn CardCaption(props: CardCaptionModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(CardCaption);
