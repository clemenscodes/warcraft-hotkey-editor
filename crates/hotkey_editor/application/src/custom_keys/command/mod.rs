mod binding_swap;
mod conflict_resolution;
mod hotkey_assignment;
pub mod keys_import;
mod layout_adoption;
mod slot_move;
mod system_hotkey_assignment;

pub use binding_swap::BindingSwap;
pub use conflict_resolution::ConflictResolution;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use hotkey_assignment::HotkeyAssignment;
pub use keys_import::KeysImport;
pub use layout_adoption::LayoutAdoption;
pub use slot_move::SlotMove;
pub use system_hotkey_assignment::SystemHotkeyAssignment;

pub trait KeysCommand: Layer<Layer = ApplicationLayer> {
    type Outcome;
}
