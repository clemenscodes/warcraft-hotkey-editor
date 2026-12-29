use crate::grid::GridBehavior;
use crate::grid::SlotSelection;
use crate::grid::TierSelection;
use crate::grid::layout::GridLayout;
use crate::grid::tile::Tile;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridQuery {
    pub slot_identities: Arc<[SlotIdentity]>,
    pub grid_layout: GridLayout,
    pub grid_behavior: GridBehavior,
    pub selection: Option<SlotSelection>,
    pub tier_selection: TierSelection,
    pub draggable_slots: Arc<[SlotIdentity]>,
}

impl Layer for GridQuery {
    type Layer = ApplicationLayer;
}

impl Query for GridQuery {
    type Output = Vec<Tile>;
}
