pub mod components;
mod model;
mod view;

pub use view::TemplateCardPreviewsView;
mod style;

use components::preview_headed_grid::PreviewHeadedGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplateCardPreviewsModel;
use model::{TemplatePreview, command_preview, research_preview};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplateCardPreviews(props: TemplateCardPreviewsModel) -> Element {
    let template = props.template;
    let onscroll = props.onscroll;
    let TemplatePreview {
        heading: command_heading,
        tiles: command_tiles,
    } = command_preview(&template);
    let TemplatePreview {
        heading: research_heading,
        tiles: research_tiles,
    } = research_preview(&template);
    rsx! {
        div {
            class: CLASS,
            onscroll: move |event| onscroll.call(event),
            PreviewHeadedGrid {
                heading: command_heading,
                tiles: command_tiles,
            }
            PreviewHeadedGrid {
                heading: research_heading,
                tiles: research_tiles,
            }
        }
    }
}

assert_component!(TemplateCardPreviews);
