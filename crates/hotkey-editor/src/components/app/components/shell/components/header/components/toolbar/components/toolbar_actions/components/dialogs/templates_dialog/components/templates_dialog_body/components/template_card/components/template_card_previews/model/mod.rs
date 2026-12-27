use super::view::TemplateCardPreviewsView;
use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_keybinds::{COMMAND_GRID_TILE_COUNT, RenderedTile, ResolvedTemplate};

#[derive(Props, Clone, PartialEq)]
pub struct TemplateCardPreviewsModel {
    pub template: ResolvedTemplate,
    pub onscroll: EventHandler<ScrollEvent>,
}

pub(super) struct TemplatePreview {
    pub(super) heading: &'static str,
    pub(super) tiles: [RenderedTile; COMMAND_GRID_TILE_COUNT],
}

pub(super) fn command_preview(template: &ResolvedTemplate) -> TemplatePreview {
    let source = template.command_tiles();
    let tiles = preview_tiles(source);
    let heading = "Command card";
    TemplatePreview { heading, tiles }
}

pub(super) fn research_preview(template: &ResolvedTemplate) -> TemplatePreview {
    let source = template.research_tiles();
    let tiles = preview_tiles(source);
    let heading = "Research menu";
    TemplatePreview { heading, tiles }
}

fn preview_tiles(source: &[RenderedTile]) -> [RenderedTile; COMMAND_GRID_TILE_COUNT] {
    let tile_list = source.to_vec();
    tile_list
        .try_into()
        .unwrap_or_else(|list: Vec<RenderedTile>| {
            panic!(
                "template preview grid must render exactly {COMMAND_GRID_TILE_COUNT} tiles, got {}",
                list.len(),
            )
        })
}

impl From<&TemplateCardPreviewsView> for TemplateCardPreviewsModel {
    fn from(view: &TemplateCardPreviewsView) -> Self {
        let TemplateCardPreviewsView { template, onscroll } = view.clone();
        Self { template, onscroll }
    }
}

impl Layer for TemplateCardPreviewsModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateCardPreviewsModel {
    type View = TemplateCardPreviewsView;
}
