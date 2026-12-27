use super::view::PreviewStripView;
use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::grid::tile::Tile;
use keybind_application::template::TemplatePreview;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewStripModel {
    pub template: TemplatePreview,
    pub onscroll: EventHandler<ScrollEvent>,
}

pub(super) struct CardPreview {
    pub(super) heading: &'static str,
    pub(super) tiles: [Tile; GridLayout::CELL_COUNT],
}

pub(super) fn command_preview(template: &TemplatePreview) -> CardPreview {
    let source = template.command_grid().tiles();
    let tiles = preview_tiles(source);
    let heading = "Command card";
    CardPreview { heading, tiles }
}

pub(super) fn research_preview(template: &TemplatePreview) -> CardPreview {
    let source = template.research_grid().tiles();
    let tiles = preview_tiles(source);
    let heading = "Research menu";
    CardPreview { heading, tiles }
}

fn preview_tiles(source: &[Tile]) -> [Tile; GridLayout::CELL_COUNT] {
    let tile_list = source.to_vec();
    tile_list.try_into().unwrap_or_else(|list: Vec<Tile>| {
        panic!(
            "template preview grid must render exactly {} tiles, got {}",
            GridLayout::CELL_COUNT,
            list.len(),
        )
    })
}

impl From<&PreviewStripView> for PreviewStripModel {
    fn from(view: &PreviewStripView) -> Self {
        let PreviewStripView { template, onscroll } = view.clone();
        Self { template, onscroll }
    }
}

impl Layer for PreviewStripModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewStripModel {
    type View = PreviewStripView;
}
