use crate::services::grid_layout::service::GridLayoutService;
use dioxus::prelude::{Signal, use_context};
use keybind_core_layout::GridLayout;

pub(crate) fn use_grid_layout() -> Signal<GridLayout> {
    use_context()
}

pub(crate) fn use_grid_layout_service() -> GridLayoutService {
    use_context()
}
