pub mod components;
mod model;
mod view;

pub use view::TemplatesDialogBodyView;
mod style;

use crate::services::viewport::use_pager_viewport;
use components::gallery_grid::GalleryGrid;
use components::pager_section::PagerSection;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplatesDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplatesDialogBody(props: TemplatesDialogBodyView) -> Element {
    let model = TemplatesDialogBodyModel::from(&props);
    let cards = model.cards;
    let pager_viewport = use_pager_viewport();
    if pager_viewport {
        return rsx! {
            div {
                class: CLASS,
                PagerSection {
                    cards,
                }
            }
        };
    }
    rsx! {
        div {
            class: CLASS,
            GalleryGrid {
                cards,
            }
        }
    }
}

assert_component!(TemplatesDialogBody);
