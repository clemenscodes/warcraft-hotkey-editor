mod category;
mod class;
pub mod slot;

use crate::identity::ObjectIdentity;
pub use category::SystemHotkeyCategory;
pub use class::SystemHotkeyClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use slot::SystemHotkeySlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkey {
    pub section: ObjectIdentity,
    pub comment: String,
    pub class: SystemHotkeyClass,
}

impl Layer for SystemHotkey {
    type Layer = ApplicationLayer;
}

impl ReadModel for SystemHotkey {}
