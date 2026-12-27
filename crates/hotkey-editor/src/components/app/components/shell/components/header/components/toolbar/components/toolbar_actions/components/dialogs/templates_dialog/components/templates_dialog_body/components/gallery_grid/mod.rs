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
pub fn GalleryGrid(props: GalleryGridModel) -> Element {
    let cards = props.cards;
    rsx! {
        div {
            class: CLASS,
            for card in cards {
                TemplateCard {
                    key: "{card.name}",
                    name: card.name.clone(),
                    description: card.description.clone(),
                    template: card.template.clone(),
                    on_apply: card.on_apply,
                }
            }
        }
    }
}

assert_component!(GalleryGrid);
