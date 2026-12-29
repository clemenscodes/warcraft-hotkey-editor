use super::view::UnresolvedRowView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnresolvedRowModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&UnresolvedRowView> for UnresolvedRowModel {
    fn from(view: &UnresolvedRowView) -> Self {
        let UnresolvedRowView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for UnresolvedRowModel {
    type Layer = PresentationLayer;
}

impl Model for UnresolvedRowModel {
    type View = UnresolvedRowView;
}
