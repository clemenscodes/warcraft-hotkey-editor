use super::view::PreviewStripView;
use dioxus::prelude::{EventHandler, ScrollEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::grid::tile::Tile;
use hotkey_editor_application::template::TemplatePreview;

#[derive(Clone, PartialEq)]
pub struct PreviewStripModel {
    pub template: TemplatePreview,
    pub scroll_handler: EventHandler<ScrollEvent>,
}

pub(super) struct CardPreview {
    pub(super) heading: &'static str,
    pub(super) tiles: [Tile; GridLayout::CELL_COUNT],
}

pub(super) fn compose_command_preview(template: &TemplatePreview) -> CardPreview {
    let source = &template.command_tiles;
    let tiles = compose_preview_tiles(source);
    let heading = "Command card";
    CardPreview { heading, tiles }
}

pub(super) fn compose_research_preview(template: &TemplatePreview) -> CardPreview {
    let source = &template.research_tiles;
    let tiles = compose_preview_tiles(source);
    let heading = "Research menu";
    CardPreview { heading, tiles }
}

fn compose_preview_tiles(source: &[Tile]) -> [Tile; GridLayout::CELL_COUNT] {
    let tiles = source.to_vec().try_into();
    tiles.expect("a grid has a tile for every cell")
}

impl From<&PreviewStripView> for PreviewStripModel {
    fn from(view: &PreviewStripView) -> Self {
        let PreviewStripView {
            template,
            scroll_handler,
        } = view.clone();
        Self {
            template,
            scroll_handler,
        }
    }
}

impl Layer for PreviewStripModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewStripModel {
    type View = PreviewStripView;
}
