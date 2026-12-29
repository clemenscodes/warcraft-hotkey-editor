use crate::slot::SlotIdentity;
use crate::slot::detail::SlotDetail;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OverrideTarget {
    pub detail: Option<SlotDetail>,
    pub active_slots: Arc<[SlotIdentity]>,
}

impl Layer for OverrideTarget {
    type Layer = ApplicationLayer;
}

impl ReadModel for OverrideTarget {}
