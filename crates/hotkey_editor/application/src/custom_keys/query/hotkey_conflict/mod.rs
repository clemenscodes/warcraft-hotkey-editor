use crate::grid::layout::GridLayout;
use crate::hotkey::HotkeyToken;
use crate::identity::ObjectIdentity;
use crate::slot::{CardContext, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyConflictQuery {
    pub slot_identities: Arc<[SlotIdentity]>,
    pub card_context: CardContext,
    pub grid_layout: GridLayout,
    pub object_identity: ObjectIdentity,
    pub hotkey_token: HotkeyToken,
}

impl Layer for HotkeyConflictQuery {
    type Layer = ApplicationLayer;
}

impl Query for HotkeyConflictQuery {
    type Output = Option<String>;
}
