use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct SearchScopePickerView;

impl Layer for SearchScopePickerView {
    type Layer = PresentationLayer;
}

impl View for SearchScopePickerView {}
