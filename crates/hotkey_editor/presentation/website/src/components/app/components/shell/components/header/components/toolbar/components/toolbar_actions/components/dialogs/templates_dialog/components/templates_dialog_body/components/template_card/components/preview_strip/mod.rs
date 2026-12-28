pub mod components;
mod model;
mod view;

pub use view::PreviewStripView;
mod style;

use components::preview_headed_grid::PreviewHeadedGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PreviewStripModel;
use model::{CardPreview, compose_command_preview, compose_research_preview};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewStrip(props: PreviewStripView) -> Element {
    let model = PreviewStripModel::from(&props);
    let template = model.template;
    let scroll_handler = model.scroll_handler;
    let CardPreview {
        heading: command_heading,
        tiles: command_tiles,
    } = compose_command_preview(&template);
    let CardPreview {
        heading: research_heading,
        tiles: research_tiles,
    } = compose_research_preview(&template);
    rsx! {
        div {
            class: CLASS,
            onscroll: move |event| scroll_handler.call(event),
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

assert_component!(PreviewStrip);
