mod model;
mod view;

pub use view::CarrierCardNameView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CarrierCardNameModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn CarrierCardName(props: CarrierCardNameView) -> Element {
    let model = CarrierCardNameModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(CarrierCardName);
