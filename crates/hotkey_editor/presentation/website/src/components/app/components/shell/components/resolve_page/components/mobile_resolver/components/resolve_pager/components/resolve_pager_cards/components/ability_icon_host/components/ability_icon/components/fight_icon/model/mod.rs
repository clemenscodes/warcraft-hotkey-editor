use super::view::FightIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct FightIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&FightIconView> for FightIconModel {
    fn from(view: &FightIconView) -> Self {
        let FightIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for FightIconModel {
    type Layer = PresentationLayer;
}

impl Model for FightIconModel {
    type View = FightIconView;
}
