use dioxus::prelude::{EventHandler, MouseEvent};
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub enum CollisionCardContent {
    Unit {
        icon_url: Option<String>,
        name: String,
        unit_id: ObjectIdentity,
    },
    Island {
        coordinate: Coordinate,
    },
}

#[derive(Clone, PartialEq)]
pub struct CollisionCardData {
    pub selection_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}
