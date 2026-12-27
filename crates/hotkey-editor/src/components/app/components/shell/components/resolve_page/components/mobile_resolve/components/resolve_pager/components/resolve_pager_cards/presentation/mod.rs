use super::model::ResolvePagerCardsModel;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveView, UnresolvedView,
};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct ResolvePagerCardsPresentation {
    pub(super) moves: Vec<MoveView>,
    pub(super) obstacles: Vec<UnresolvedView>,
    pub(super) is_clear: bool,
}

impl From<&ResolvePagerCardsModel> for ResolvePagerCardsPresentation {
    fn from(props: &ResolvePagerCardsModel) -> Self {
        let moves = match &props.section {
            Some(section) => section.moves().to_vec(),
            None => Vec::new(),
        };
        let obstacles = props.obstacles.clone();
        let is_clear = moves.is_empty() && obstacles.is_empty();
        Self {
            moves,
            obstacles,
            is_clear,
        }
    }
}

impl Layer for ResolvePagerCardsPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ResolvePagerCardsPresentation {
    type Model = ResolvePagerCardsModel;
}
