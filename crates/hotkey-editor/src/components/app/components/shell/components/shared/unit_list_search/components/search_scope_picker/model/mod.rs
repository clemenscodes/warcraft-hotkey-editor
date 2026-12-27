use super::view::SearchScopePickerView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct SearchScopePickerModel;

impl From<&SearchScopePickerView> for SearchScopePickerModel {
    fn from(_view: &SearchScopePickerView) -> Self {
        Self
    }
}

impl Layer for SearchScopePickerModel {
    type Layer = PresentationLayer;
}

impl Model for SearchScopePickerModel {
    type View = SearchScopePickerView;
}
