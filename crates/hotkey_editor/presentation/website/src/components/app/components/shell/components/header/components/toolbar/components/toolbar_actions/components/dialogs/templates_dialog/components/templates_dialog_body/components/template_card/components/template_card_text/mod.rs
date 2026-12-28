pub mod components;
mod model;
mod view;

pub use view::TemplateCardTextView;
mod style;

use components::summary_text::SummaryText;
use components::template_card_name::TemplateCardName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplateCardTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplateCardText(props: TemplateCardTextView) -> Element {
    let model = TemplateCardTextModel::from(&props);
    let name = model.name.clone();
    let description = model.description.clone();
    rsx! {
        div {
            class: CLASS,
            TemplateCardName {
                name,
            }
            SummaryText {
                description,
            }
        }
    }
}

assert_component!(TemplateCardText);
