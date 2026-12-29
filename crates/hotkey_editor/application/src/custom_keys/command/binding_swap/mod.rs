use crate::custom_keys::command::KeysCommand;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BindingSwap {
    pub source: ObjectIdentity,
    pub target: ObjectIdentity,
}

impl Layer for BindingSwap {
    type Layer = ApplicationLayer;
}

impl KeysCommand for BindingSwap {
    type Outcome = ();
}
