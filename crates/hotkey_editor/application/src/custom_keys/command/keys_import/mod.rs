mod count;

use crate::custom_keys::command::KeysCommand;
pub use count::BindingCount;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeysImport {
    pub text: String,
}

impl Layer for KeysImport {
    type Layer = ApplicationLayer;
}

impl KeysCommand for KeysImport {
    type Outcome = BindingCount;
}
