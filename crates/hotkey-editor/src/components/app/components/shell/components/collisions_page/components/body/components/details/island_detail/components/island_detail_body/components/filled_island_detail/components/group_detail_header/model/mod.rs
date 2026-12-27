use super::view::GroupDetailHeaderView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct GroupDetailHeaderModel {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl From<&GroupDetailHeaderView> for GroupDetailHeaderModel {
    fn from(view: &GroupDetailHeaderView) -> Self {
        let GroupDetailHeaderView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for GroupDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for GroupDetailHeaderModel {
    type View = GroupDetailHeaderView;
}
