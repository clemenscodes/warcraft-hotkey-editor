use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct EditorHistoryIdentity;

impl Layer for EditorHistoryIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for EditorHistoryIdentity {}

impl Identifier for EditorHistoryIdentity {}
