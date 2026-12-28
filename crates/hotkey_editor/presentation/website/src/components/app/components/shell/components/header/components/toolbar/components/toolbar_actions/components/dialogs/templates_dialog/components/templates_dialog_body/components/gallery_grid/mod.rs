mod model;
mod view;

pub use view::GalleryGridView;
mod style;

use super::template_card::TemplateCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GalleryGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GalleryGrid(props: GalleryGridView) -> Element {
    let model = GalleryGridModel::from(&props);
    let cards = model.cards;
    rsx! {
        div {
            class: CLASS,
            for card in cards {
                TemplateCard {
                    key: "{card.name}",
                    name: card.name.clone(),
                    description: card.description.clone(),
                    template: card.template.clone(),
                    adoption_handler: card.adoption_handler,
                }
            }
        }
    }
}

assert_component!(GalleryGrid);
