use super::model::ResolvePagerCardsModel;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveView, UnresolvedView,
};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct ResolvePagerCardsPresentation {
    pub(super) moves: Vec<MoveView>,
    pub(super) obstacles: Vec<UnresolvedView>,
}

impl From<&ResolvePagerCardsModel> for ResolvePagerCardsPresentation {
    fn from(props: &ResolvePagerCardsModel) -> Self {
        let section = props.section.as_ref();
        let moves = section.map_or_else(Vec::new, |section| section.moves().to_vec());
        let obstacles = props.obstacles.clone();
        Self { moves, obstacles }
    }
}

impl Layer for ResolvePagerCardsPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ResolvePagerCardsPresentation {
    type Model = ResolvePagerCardsModel;
}
