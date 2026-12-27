pub mod components;
mod model;
mod view;

pub use view::PreviewStripView;
mod style;

use components::preview_headed_grid::PreviewHeadedGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PreviewStripModel;
use model::{CardPreview, command_preview, research_preview};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewStrip(props: PreviewStripModel) -> Element {
    let template = props.template;
    let onscroll = props.onscroll;
    let CardPreview {
        heading: command_heading,
        tiles: command_tiles,
    } = command_preview(&template);
    let CardPreview {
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

assert_component!(PreviewStrip);
