use super::model::InventoryDragOverlayModel;
use dioxus::prelude::{Asset, ReadableExt, asset, manganis};

const SLOT_FRAME_GOLD: Asset = asset!("/assets/webui/widgets/listitems/list-item-focus-border.png");

pub(super) struct DragFollowerView {
    pub(super) tooltip_position: String,
    pub(super) label: String,
}

pub(super) fn use_inventory_drag_overlay(
    props: &InventoryDragOverlayModel,
) -> Option<DragFollowerView> {
    let follower = props.drag_follower.read().clone()?;
    let frame_address = SLOT_FRAME_GOLD;
    let tooltip_position = format!(
        "left: {left_side}px; top: {top}px; width: {width}px; height: {height}px; \
         --wc3-slot-frame: url('{frame_address}');",
        left_side = follower.left_side(),
        top = follower.top(),
        width = follower.width(),
        height = follower.height(),
    );
    let label = follower.label().to_string();
    let view = DragFollowerView {
        tooltip_position,
        label,
    };
    Some(view)
}
