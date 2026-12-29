use crate::grid::layout::GridLayout;
use crate::grid::tile::Tile;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TemplatePreview {
    pub name: String,
    pub description: String,
    pub text: String,
    pub grid_layout: GridLayout,
    pub command_tiles: Vec<Tile>,
    pub research_tiles: Vec<Tile>,
}

impl Layer for TemplatePreview {
    type Layer = ApplicationLayer;
}

impl ReadModel for TemplatePreview {}
