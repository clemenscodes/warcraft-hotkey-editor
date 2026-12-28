mod model;
mod view;

pub use view::CardCaptionView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardCaptionModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn CardCaption(props: CardCaptionView) -> Element {
    let model = CardCaptionModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(CardCaption);
