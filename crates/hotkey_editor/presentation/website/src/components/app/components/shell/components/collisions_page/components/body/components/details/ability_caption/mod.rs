mod model;
mod view;

pub use view::AbilityCaptionView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AbilityCaptionModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn AbilityCaption(props: AbilityCaptionView) -> Element {
    let model = AbilityCaptionModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(AbilityCaption);
