pub mod components;
mod model;
mod presentation;
mod view;
pub use view::TemplateCardView;
mod style;

use crate::components::app::components::shell::components::carousel_dots::CarouselDots;
use components::preview_strip::PreviewStrip;
use components::template_card_text::TemplateCardText;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplateCardModel;
use presentation::{PREVIEW_GRID_COUNT, TemplateCardPresentation, use_template_card};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplateCard(props: TemplateCardView) -> Element {
    let model = TemplateCardModel::from(&props);
    let name = model.name.clone();
    let description = model.description.clone();
    let template = model.template.clone();
    let TemplateCardPresentation {
        click_handler,
        scroll_handler,
        active_grid_index,
    } = use_template_card(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            TemplateCardText {
                name,
                description,
            }
            PreviewStrip {
                template,
                scroll_handler,
            }
            CarouselDots {
                grid_count: PREVIEW_GRID_COUNT,
                active_grid_index,
            }
        }
    }
}

assert_component!(TemplateCard);
