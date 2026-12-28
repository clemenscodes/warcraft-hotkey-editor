mod model;
mod view;

pub use view::TemplateCardNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplateCardNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplateCardName(props: TemplateCardNameView) -> Element {
    let model = TemplateCardNameModel::from(&props);
    let name = model.name.clone();
    rsx! {
        h3 {
            class: CLASS,
            {name}
        }
    }
}

assert_component!(TemplateCardName);
