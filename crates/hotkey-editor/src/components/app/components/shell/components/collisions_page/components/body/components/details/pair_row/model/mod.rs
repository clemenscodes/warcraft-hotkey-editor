use super::state::AbilityPair;
use super::view::PairRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PairRowModel {
    pub pair: Option<AbilityPair>,
}

impl From<&PairRowView> for PairRowModel {
    fn from(view: &PairRowView) -> Self {
        let PairRowView { pair } = view.clone();
        Self { pair }
    }
}

impl Layer for PairRowModel {
    type Layer = PresentationLayer;
}

impl Model for PairRowModel {
    type View = PairRowView;
}
