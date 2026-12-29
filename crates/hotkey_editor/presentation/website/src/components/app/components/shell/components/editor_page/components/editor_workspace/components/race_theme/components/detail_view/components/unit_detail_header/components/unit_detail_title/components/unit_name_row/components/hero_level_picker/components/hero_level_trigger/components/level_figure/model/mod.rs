use super::view::LevelFigureView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LevelFigureModel {
    pub text: String,
}

impl From<&LevelFigureView> for LevelFigureModel {
    fn from(view: &LevelFigureView) -> Self {
        let LevelFigureView { text } = view.clone();
        Self { text }
    }
}

impl Layer for LevelFigureModel {
    type Layer = PresentationLayer;
}

impl Model for LevelFigureModel {
    type View = LevelFigureView;
}
